#!/usr/bin/env python3
"""Interactive 24-bit TrueColor TUI for browsing, live-switching, and writing themes."""

from __future__ import annotations

import copy
import fcntl
import os
import re
import select
import shutil
import signal
import struct
import subprocess
import sys
import termios
import time
import tty
from dataclasses import dataclass, field
from pathlib import Path

from apply import (
    HEX_RE,
    PALETTES_DIR,
    REQUIRED_COLORS,
    THEME_NAME_RE,
    Palette,
    ThemeError,
    ThemeState,
    apply_theme,
    list_palettes,
    load_palette,
    load_state,
    save_palette,
)

ANSI_NAMES = (
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "br_black",
    "br_red",
    "br_green",
    "br_yellow",
    "br_blue",
    "br_magenta",
    "br_cyan",
    "br_white",
)

EDITOR_SECTIONS = ("all", "meta", "surfaces", "accents", "ansi", "tools")


@dataclass(frozen=True)
class Span:
    text: str
    fg: str | None = None
    bg: str | None = None
    bold: bool = False
    italic: bool = False
    dim: bool = False


@dataclass(frozen=True)
class EditorField:
    section: str
    group: str
    key: str
    label: str
    kind: str  # "text" | "variant" | "color" | "ansi" | "tool"
    index: int = -1


def _build_editor_fields() -> list[EditorField]:
    fields = [
        EditorField("meta", "Meta", "display_name", "Display Name", "text"),
        EditorField("meta", "Meta", "variant", "Variant", "variant"),
    ]
    surfaces = (
        ("bg", "Background"),
        ("bg_alt", "Alt Surface"),
        ("bg_highlight", "Highlight"),
        ("bg_crust", "Crust Surface"),
        ("fg", "Foreground"),
        ("fg_emphasis", "Emphasis"),
        ("fg_bright", "Bright Text"),
        ("fg_muted", "Muted Text"),
        ("fg_subtle", "Subtle Text"),
        ("on_accent", "On Accent"),
        ("cursor", "Cursor"),
        ("cursor_text", "Cursor Text"),
        ("selection_bg", "Selection Bg"),
        ("selection_fg", "Selection Fg"),
        ("border", "Border"),
        ("border_active", "Active Border"),
    )
    for k, label in surfaces:
        fields.append(EditorField("surfaces", "Surfaces & Text", k, label, "color"))

    accents = (
        ("red", "Red"),
        ("orange", "Orange"),
        ("yellow", "Yellow"),
        ("green", "Green"),
        ("cyan", "Cyan"),
        ("blue", "Blue"),
        ("violet", "Violet"),
        ("magenta", "Magenta"),
    )
    for k, label in accents:
        fields.append(EditorField("accents", "Semantic Accents", k, label, "color"))

    for idx, name in enumerate(ANSI_NAMES):
        fields.append(EditorField("ansi", "ANSI 0-15", name, f"[{idx:02d}] {name}", "ansi", index=idx))

    tools = (
        ("nvim_plugin", "Neovim Plugin"),
        ("nvim_colorscheme", "Neovim Scheme"),
        ("superfile_syntax", "Superfile Syntax"),
        ("sofka_skin", "Sofka Skin"),
    )
    for k, label in tools:
        fields.append(EditorField("tools", "Tool Mappings", k, label, "tool"))

    return fields


ALL_EDITOR_FIELDS = _build_editor_fields()


def _hex_to_rgb(h: str) -> tuple[int, int, int]:
    return int(h[1:3], 16), int(h[3:5], 16), int(h[5:7], 16)


def _rgb_to_hex(r: int, g: int, b: int) -> str:
    return f"#{max(0, min(255, r)):02x}{max(0, min(255, g)):02x}{max(0, min(255, b)):02x}"


def _blend(h1: str, h2: str, t: float) -> str:
    r1, g1, b1 = _hex_to_rgb(h1)
    r2, g2, b2 = _hex_to_rgb(h2)
    return _rgb_to_hex(round(r1 + (r2 - r1) * t), round(g1 + (g2 - g1) * t), round(b1 + (b2 - b1) * t))


def _nudge_hex(h: str, delta: float) -> str:
    target = "#ffffff" if delta > 0 else "#000000"
    return _blend(h, target, abs(delta))


def _sgr(span: Span) -> str:
    codes: list[str] = ["0"]
    if span.bold:
        codes.append("1")
    if span.dim:
        codes.append("2")
    if span.italic:
        codes.append("3")
    if span.fg and HEX_RE.match(span.fg):
        r, g, b = _hex_to_rgb(span.fg)
        codes.append(f"38;2;{r};{g};{b}")
    if span.bg and HEX_RE.match(span.bg):
        r, g, b = _hex_to_rgb(span.bg)
        codes.append(f"48;2;{r};{g};{b}")
    return f"\x1b[{';'.join(codes)}m"


def _sanitize(text: str) -> str:
    return text.replace("\r", " ").replace("\n", " ").replace("\t", " ")


def _render_spans(spans: list[Span], width: int, fill_fg: str, fill_bg: str) -> str:
    """Render a list of Spans truncated/padded to exact visible column width."""
    if width <= 0:
        return ""
    out: list[str] = []
    remaining = width
    for sp in spans:
        if remaining <= 0:
            break
        txt = _sanitize(sp.text)
        if not txt:
            continue
        if len(txt) > remaining:
            txt = txt[:remaining]
        fg = sp.fg or fill_fg
        bg = sp.bg or fill_bg
        out.append(_sgr(Span(txt, fg=fg, bg=bg, bold=sp.bold, italic=sp.italic, dim=sp.dim)))
        out.append(txt)
        remaining -= len(txt)
    if remaining > 0:
        out.append(_sgr(Span("", fg=fill_fg, bg=fill_bg)))
        out.append(" " * remaining)
    out.append("\x1b[0m")
    return "".join(out)


def _box_top(width: int, title_spans: list[Span], border_fg: str, bg: str) -> list[Span]:
    if width < 4:
        return [Span("─" * width, fg=border_fg, bg=bg)]
    inner = width - 2
    spans: list[Span] = [Span("╭", fg=border_fg, bg=bg)]
    used = 0
    for sp in title_spans:
        if used >= inner - 1:
            break
        t = _sanitize(sp.text)[: max(0, inner - 1 - used)]
        if t:
            spans.append(Span(t, fg=sp.fg or border_fg, bg=sp.bg or bg, bold=sp.bold, italic=sp.italic, dim=sp.dim))
            used += len(t)
    if used < inner:
        spans.append(Span("─" * (inner - used), fg=border_fg, bg=bg))
    spans.append(Span("╮", fg=border_fg, bg=bg))
    return spans


def _box_bottom(width: int, hint_spans: list[Span], border_fg: str, bg: str) -> list[Span]:
    if width < 4:
        return [Span("─" * width, fg=border_fg, bg=bg)]
    inner = width - 2
    hint_len = sum(len(_sanitize(s.text)) for s in hint_spans)
    spans: list[Span] = [Span("╰", fg=border_fg, bg=bg)]
    if hint_spans and hint_len < inner - 2:
        fill = inner - hint_len
        spans.append(Span("─" * (fill - 1), fg=border_fg, bg=bg))
        spans.extend(hint_spans)
        spans.append(Span("─", fg=border_fg, bg=bg))
    else:
        spans.append(Span("─" * inner, fg=border_fg, bg=bg))
    spans.append(Span("╯", fg=border_fg, bg=bg))
    return spans


def _box_row(width: int, content: list[Span], border_fg: str, fg: str, bg: str) -> list[Span]:
    if width < 3:
        return [Span("│" * width, fg=border_fg, bg=bg)]
    inner = width - 2
    spans: list[Span] = [Span("│", fg=border_fg, bg=bg)]
    used = 0
    for sp in content:
        if used >= inner:
            break
        txt = _sanitize(sp.text)
        if not txt:
            continue
        if len(txt) > inner - used:
            txt = txt[: inner - used]
        spans.append(Span(txt, fg=sp.fg or fg, bg=sp.bg or bg, bold=sp.bold, italic=sp.italic, dim=sp.dim))
        used += len(txt)
    if used < inner:
        spans.append(Span(" " * (inner - used), fg=fg, bg=bg))
    spans.append(Span("│", fg=border_fg, bg=bg))
    return spans


def derive_palette_colors(p: Palette) -> Palette:
    """Derive surfaces, selection, borders, and ANSI 0-15 from core bg/fg/accents."""
    draft = copy.deepcopy(p)
    c = draft.colors
    bg = c["bg"]
    fg = c["fg"]
    is_light = draft.variant == "light"

    if is_light:
        c["bg_alt"] = _nudge_hex(bg, -0.05)
        c["bg_highlight"] = _nudge_hex(bg, -0.12)
        c["bg_crust"] = _nudge_hex(bg, -0.08)
        c["fg_emphasis"] = _nudge_hex(fg, -0.08)
        c["fg_bright"] = fg
        c["fg_muted"] = _blend(bg, fg, 0.42)
        c["fg_subtle"] = _blend(bg, fg, 0.68)
        c["on_accent"] = bg
    else:
        c["bg_alt"] = _nudge_hex(bg, 0.08)
        c["bg_highlight"] = _nudge_hex(bg, 0.15)
        c["bg_crust"] = _nudge_hex(bg, -0.04)
        c["fg_emphasis"] = _nudge_hex(fg, 0.10)
        c["fg_bright"] = _nudge_hex(fg, 0.24)
        c["fg_muted"] = _blend(bg, fg, 0.42)
        c["fg_subtle"] = _blend(bg, fg, 0.64)
        c["on_accent"] = bg

    c["cursor_text"] = bg
    c["selection_bg"] = c["bg_highlight"]
    c["selection_fg"] = c["fg_bright"]
    c["border"] = _blend(bg, fg, 0.30)
    c["border_active"] = c["blue"]

    draft.ansi_normal[:] = [
        c["bg_alt"] if not is_light else c["fg_emphasis"],
        c["red"],
        c["green"],
        c["yellow"],
        c["blue"],
        c["magenta"],
        c["cyan"],
        c["fg"],
    ]
    draft.ansi_bright[:] = [
        c["fg_muted"],
        _nudge_hex(c["red"], -0.08 if is_light else 0.08),
        _nudge_hex(c["green"], -0.08 if is_light else 0.08),
        _nudge_hex(c["yellow"], -0.08 if is_light else 0.08),
        _nudge_hex(c["blue"], -0.08 if is_light else 0.08),
        _nudge_hex(c["violet"], -0.08 if is_light else 0.08),
        _nudge_hex(c["cyan"], -0.08 if is_light else 0.08),
        c["fg_bright"],
    ]
    return draft


@dataclass
class NewThemeForm:
    focus: int = 0  # 0=name, 1=display_name, 2=base, 3=variant
    name: str = ""
    display_name: str = ""
    display_touched: bool = False
    base_idx: int = 0
    variant: str = "dark"
    error: str = ""


@dataclass
class EditorState:
    palette: Palette
    is_new: bool = False
    dirty: bool = False
    section_idx: int = 0
    cursor: int = 0
    scroll: int = 0
    editing_field: bool = False
    edit_buffer: str = ""
    edit_error: str = ""
    confirm_discard: bool = False


@dataclass
class AppState:
    state: ThemeState
    initial_state: ThemeState
    palettes: dict[str, Palette] = field(default_factory=dict)
    names: list[str] = field(default_factory=list)
    cursor: int = 0
    scroll: int = 0
    filter_mode: bool = False
    filter_text: str = ""
    live_sync: bool = True
    pending_apply_at: float | None = None
    status_msg: str = "Ready"
    status_kind: str = "info"  # "info" | "ok" | "err"
    mode: str = "browse"  # "browse" | "new_modal" | "editor" | "confirm_delete"
    new_form: NewThemeForm | None = None
    editor: EditorState | None = None
    delete_target: str | None = None

    def filtered_names(self) -> list[str]:
        if not self.filter_text:
            return self.names
        q = self.filter_text.lower()
        return [
            n
            for n in self.names
            if q in n.lower() or q in self.palettes[n].display_name.lower()
        ]

    def selected_name(self) -> str | None:
        items = self.filtered_names()
        if not items:
            return None
        self.cursor = max(0, min(self.cursor, len(items) - 1))
        return items[self.cursor]

    def active_palette(self) -> Palette:
        if self.state.theme in self.palettes:
            return self.palettes[self.state.theme]
        return next(iter(self.palettes.values()))

    def preview_palette(self) -> Palette:
        if self.mode == "editor" and self.editor is not None:
            return self.editor.palette
        sel = self.selected_name()
        if sel and sel in self.palettes:
            return self.palettes[sel]
        return self.active_palette()


def load_app_state() -> AppState:
    state = load_state()
    names = list_palettes()
    if not names:
        raise ThemeError(f"No palettes found under {PALETTES_DIR}")
    palettes: dict[str, Palette] = {}
    for name in names:
        palettes[name] = load_palette(name)
    idx = names.index(state.theme) if state.theme in names else 0
    return AppState(
        state=state,
        initial_state=state,
        palettes=palettes,
        names=names,
        cursor=idx,
        status_msg=f"Loaded {len(names)} themes from ~/.config/themes/palettes",
        status_kind="info",
    )


def _get_field_value(p: Palette, fld: EditorField) -> str:
    if fld.kind == "text":
        return p.display_name
    if fld.kind == "variant":
        return p.variant
    if fld.kind == "color":
        return p.colors[fld.key]
    if fld.kind == "ansi":
        return p.ansi_normal[fld.index] if fld.index < 8 else p.ansi_bright[fld.index - 8]
    if fld.kind == "tool":
        return p.tools.get(fld.key, "")
    return ""


def _set_field_value(p: Palette, fld: EditorField, value: str) -> None:
    if fld.kind == "text":
        p.display_name = value.strip() or p.name
    elif fld.kind == "variant":
        if value not in ("dark", "light"):
            raise ThemeError("Variant must be 'dark' or 'light'")
        p.variant = value
    elif fld.kind == "color":
        clean = value if value.startswith("#") else f"#{value}"
        if not HEX_RE.match(clean):
            raise ThemeError(f"Expected #rrggbb hex, got {value!r}")
        p.colors[fld.key] = clean.lower()
    elif fld.kind == "ansi":
        clean = value if value.startswith("#") else f"#{value}"
        if not HEX_RE.match(clean):
            raise ThemeError(f"Expected #rrggbb hex, got {value!r}")
        if fld.index < 8:
            p.ansi_normal[fld.index] = clean.lower()
        else:
            p.ansi_bright[fld.index - 8] = clean.lower()
    elif fld.kind == "tool":
        p.tools[fld.key] = value.strip()


def _visible_editor_fields(ed: EditorState) -> list[EditorField]:
    sec = EDITOR_SECTIONS[ed.section_idx]
    if sec == "all":
        return ALL_EDITOR_FIELDS
    return [f for f in ALL_EDITOR_FIELDS if f.section == sec]


def _build_preview_lines(p: Palette, state: ThemeState, width: int, height: int, chrome: dict[str, str]) -> list[list[Span]]:
    """Build lines for the right-hand 24-bit Live Preview pane."""
    c = p.colors
    bg = c["bg"]
    fg = c["fg"]
    lines: list[list[Span]] = []

    # Theme identity header
    lines.append(
        [
            Span("  "),
            Span(f" {p.display_name} ", fg=c["on_accent"], bg=c["blue"], bold=True),
            Span(" "),
            Span(f" {p.variant.upper()} ", fg=c["on_accent"], bg=c["yellow"] if p.variant == "light" else c["cyan"], bold=True),
            Span(f"  {p.name}.toml", fg=c["fg_muted"], bg=bg),
        ]
    )
    lines.append([Span("", fg=fg, bg=bg)])

    # Swatch grid (compact, crisp — fits comfortably in 24-row terminals)
    row1 = [("bg", c["bg"]), ("alt", c["bg_alt"]), ("hl", c["bg_highlight"]), ("crust", c["bg_crust"]), ("fg", c["fg"]), ("mute", c["fg_muted"])]
    sp_r1: list[Span] = [Span("  Surfaces   ", fg=c["fg_emphasis"], bg=bg, bold=True)]
    for name, hx in row1:
        sp_r1.extend([Span("██", fg=hx, bg=bg), Span(f" {name} ", fg=c["fg_subtle"], bg=bg)])
    lines.append(sp_r1)

    row2 = [("red", c["red"]), ("org", c["orange"]), ("ylw", c["yellow"]), ("grn", c["green"]), ("cyn", c["cyan"]), ("blu", c["blue"]), ("vlt", c["violet"]), ("mag", c["magenta"])]
    sp_r2: list[Span] = [Span("  Accents    ", fg=c["fg_emphasis"], bg=bg, bold=True)]
    for name, hx in row2:
        sp_r2.extend([Span("██", fg=hx, bg=bg), Span(f"{name} ", fg=c["fg_subtle"], bg=bg)])
    lines.append(sp_r2)

    sp_ansi: list[Span] = [Span("  ANSI 0-15  ", fg=c["fg_emphasis"], bg=bg, bold=True)]
    for hx in p.ansi_normal:
        sp_ansi.append(Span("██", fg=hx, bg=bg))
    sp_ansi.append(Span(" ", bg=bg))
    for hx in p.ansi_bright:
        sp_ansi.append(Span("██", fg=hx, bg=bg))
    lines.append(sp_ansi)
    lines.append([Span("", bg=bg)])

    # Neovim code preview box
    box_w = max(24, width - 4)
    if height >= 12:
        lines.append([Span("  ", bg=bg), *_box_top(box_w, [Span("─ Neovim ", fg=c["blue"], bg=bg, bold=True), Span(f"({p.tools.get('nvim_colorscheme', 'custom')}) ", fg=c["fg_muted"], bg=bg)], c["border"], bg)])
        code_rows = [
            [
                Span(" 1 ", fg=c["fg_muted"], bg=bg),
                Span("local ", fg=c["violet"], bg=bg),
                Span("theme", fg=c["fg_emphasis"], bg=bg),
                Span(" = ", fg=c["fg"], bg=bg),
                Span("require", fg=c["blue"], bg=bg),
                Span("(", fg=c["fg"], bg=bg),
                Span('"zahaan.theme"', fg=c["green"], bg=bg),
                Span(")", fg=c["fg"], bg=bg),
            ],
            [
                Span(" 2 ", fg=c["yellow"], bg=c["bg_alt"], bold=True),
                Span("if ", fg=c["magenta"], bg=c["bg_alt"]),
                Span("theme.variant", fg=c["cyan"], bg=c["bg_alt"]),
                Span(" == ", fg=c["fg"], bg=c["bg_alt"]),
                Span(f'"{p.variant}"', fg=c["green"], bg=c["bg_alt"]),
                Span(" then", fg=c["magenta"], bg=c["bg_alt"]),
                Span(" " * box_w, bg=c["bg_alt"]),
            ],
            [
                Span(" 3 ", fg=c["fg_muted"], bg=bg),
                Span("  return ", fg=c["magenta"], bg=bg),
                Span("{ ", fg=c["fg"], bg=bg),
                Span("bg", fg=c["cyan"], bg=bg),
                Span(" = ", fg=c["fg"], bg=bg),
                Span(f'"{c["bg"]}"', fg=c["orange"], bg=bg),
                Span(", ", fg=c["fg"], bg=bg),
                Span("ok", fg=c["cyan"], bg=bg),
                Span(" = ", fg=c["fg"], bg=bg),
                Span("true", fg=c["orange"], bg=bg),
                Span(" }", fg=c["fg"], bg=bg),
            ],
        ]
        for crow in code_rows:
            lines.append([Span("  ", bg=bg), *_box_row(box_w, crow, c["border"], fg, bg)])
        lualine = [
            Span("   ", fg=c["on_accent"], bg=c["cyan"], bold=True),
            Span("", fg=c["cyan"], bg=c["bg_alt"]),
            Span(" lua/zahaan/theme.lua ", fg=c["fg_bright"], bg=c["bg_alt"]),
            Span(" " * box_w, bg=c["bg_alt"]),
        ]
        lines.append([Span("  ", bg=bg), *_box_row(box_w, lualine, c["border"], fg, bg)])
        lines.append([Span("  ", bg=bg), *_box_bottom(box_w, [], c["border"], bg)])
        lines.append([Span("", bg=bg)])

    # Starship + tmux + Superfile/K9s mockup
    if height >= 19:
        lines.append([Span("  ", bg=bg), *_box_top(box_w, [Span("─ Starship · tmux · TUIs ", fg=c["cyan"], bg=bg, bold=True)], c["border_active"], bg)])
        lines.append(
            [
                Span("  ", bg=bg),
                *_box_row(
                    box_w,
                    [
                        Span(" ~/.config", fg=c["cyan"], bg=bg, bold=True),
                        Span(" on ", fg=fg, bg=bg),
                        Span("development", fg=c["violet"], bg=bg, bold=True),
                        Span(" [!?]", fg=c["red"], bg=bg, bold=True),
                        Span(" (ap-south-1)", fg=c["yellow"], bg=bg, bold=True),
                    ],
                    c["border_active"],
                    fg,
                    bg,
                ),
            ]
        )
        lines.append(
            [
                Span("  ", bg=bg),
                *_box_row(
                    box_w,
                    [
                        Span(" ❯ ", fg=c["green"], bg=bg, bold=True),
                        Span("theme ", fg=fg, bg=bg),
                        Span(p.name, fg=c["blue"], bg=bg),
                        Span("█", fg=c["cursor"], bg=bg),
                    ],
                    c["border_active"],
                    fg,
                    bg,
                ),
            ]
        )
        tmux_left = [
            Span(" main ", fg=c["on_accent"], bg=c["cyan"], bold=True),
            Span("", fg=c["cyan"], bg=c["bg_alt"]),
        ]
        if box_w - 2 >= 47:
            tmux_left.extend([
                Span(" zahaan ", fg=c["fg_emphasis"], bg=c["bg_alt"]),
                Span("", fg=c["bg_alt"], bg=bg),
                Span("", fg=bg, bg=c["bg_alt"]),
            ])
        tmux_left.extend([
            Span(" 0 ", fg=c["yellow"], bg=c["bg_alt"], bold=True),
            Span("", fg=c["bg_alt"], bg=c["yellow"]),
            Span(" .config ", fg=c["on_accent"], bg=c["yellow"], bold=True),
            Span("", fg=c["yellow"], bg=bg),
        ])
        tmux_right = [
            Span("", fg=c["bg_alt"], bg=bg),
            Span(" 21:05 ", fg=c["fg_emphasis"], bg=c["bg_alt"]),
            Span("", fg=c["blue"], bg=c["bg_alt"]),
            Span(" host ", fg=c["on_accent"], bg=c["blue"], bold=True),
        ]
        used_w = sum(len(s.text) for s in tmux_left + tmux_right)
        mid_pad = max(1, box_w - 2 - used_w)
        tmux_row = tmux_left + [Span(" " * mid_pad, bg=bg)] + tmux_right
        lines.append([Span("  ", bg=bg), *_box_row(box_w, tmux_row, c["border_active"], fg, bg)])
        lines.append(
            [
                Span("  ", bg=bg),
                *_box_row(
                    box_w,
                    [
                        Span(" spf ", fg=c["on_accent"], bg=c["blue"], bold=True),
                        Span(" border ", fg=c["border_active"], bg=bg),
                        Span("selected", fg=c["cyan"], bg=c["bg_highlight"]),
                        Span("  k9s ", fg=c["on_accent"], bg=c["green"], bold=True),
                        Span(" ok ", fg=c["green"], bg=bg),
                        Span("warn ", fg=c["yellow"], bg=bg),
                        Span("err", fg=c["red"], bg=bg),
                    ],
                    c["border_active"],
                    fg,
                    bg,
                ),
            ]
        )
        lines.append([Span("  ", bg=bg), *_box_bottom(box_w, [], c["border_active"], bg)])

    while len(lines) < height:
        lines.append([Span("", bg=bg)])
    return lines[:height]


def _build_browse_left(app: AppState, width: int, height: int, c: dict[str, str]) -> list[list[Span]]:
    items = app.filtered_names()
    lines: list[list[Span]] = []

    if app.filter_mode or app.filter_text:
        lines.append(
            [
                Span(" / ", fg=c["on_accent"], bg=c["yellow"], bold=True),
                Span(f" {app.filter_text}", fg=c["fg_bright"], bg=c["bg_alt"]),
                Span("▌" if app.filter_mode else "", fg=c["cursor"], bg=c["bg_alt"]),
            ]
        )
        lines.append([Span("─" * width, fg=c["border"], bg=c["bg"])])

    list_h = max(1, height - len(lines))
    if not items:
        lines.append([Span("  (no matching themes)", fg=c["fg_muted"], bg=c["bg"])])
    else:
        app.cursor = max(0, min(app.cursor, len(items) - 1))
        if app.cursor < app.scroll:
            app.scroll = app.cursor
        elif app.cursor >= app.scroll + list_h:
            app.scroll = app.cursor - list_h + 1

        visible = items[app.scroll : app.scroll + list_h]
        for offset, name in enumerate(visible):
            idx = app.scroll + offset
            p = app.palettes[name]
            pc = p.colors
            selected = idx == app.cursor
            active = name == app.state.theme
            row_bg = c["bg_highlight"] if selected else c["bg"]
            row_fg = c["fg_bright"] if selected else (c["fg_emphasis"] if active else c["fg"])
            pointer = Span(" ❯ ", fg=c["cyan"], bg=row_bg, bold=True) if selected else Span("   ", bg=row_bg)
            dot = Span("● ", fg=c["green"], bg=row_bg, bold=True) if active else Span("  ", bg=row_bg)
            tag = f"[{p.variant}]".ljust(7)
            swatch_w = 5  # 4 color blocks + 1 space
            name_w = max(6, width - 5 - 7 - swatch_w - 2)
            disp_raw = (name[: name_w - 1] + "…") if len(name) > name_w else name
            disp = disp_raw.ljust(name_w + 1)
            lines.append(
                [
                    pointer,
                    dot,
                    Span(disp, fg=row_fg, bg=row_bg, bold=selected or active),
                    Span("█", fg=pc["bg"], bg=row_bg),
                    Span("█", fg=pc["blue"], bg=row_bg),
                    Span("█", fg=pc["cyan"], bg=row_bg),
                    Span("█ ", fg=pc["yellow"], bg=row_bg),
                    Span(tag, fg=c["yellow"] if p.variant == "light" else c["fg_muted"], bg=row_bg),
                ]
            )

    while len(lines) < height:
        lines.append([Span("", bg=c["bg"])])
    return lines[:height]


def _build_editor_left(app: AppState, width: int, height: int, c: dict[str, str]) -> list[list[Span]]:
    ed = app.editor
    assert ed is not None
    p = ed.palette
    lines: list[list[Span]] = []

    # Section tabs
    tab_spans: list[Span] = [Span(" ", bg=c["bg"])]
    for i, sec in enumerate(EDITOR_SECTIONS):
        active_tab = i == ed.section_idx
        tbg = c["blue"] if active_tab else c["bg_alt"]
        tfg = c["on_accent"] if active_tab else c["fg_muted"]
        tab_spans.append(Span(f" {sec} ", fg=tfg, bg=tbg, bold=active_tab))
        tab_spans.append(Span(" ", bg=c["bg"]))
    lines.append(tab_spans)
    lines.append([Span("─" * width, fg=c["border"], bg=c["bg"])])

    fields = _visible_editor_fields(ed)
    ed.cursor = max(0, min(ed.cursor, max(0, len(fields) - 1)))
    list_h = max(1, height - len(lines) - (2 if ed.editing_field or ed.edit_error or ed.confirm_discard else 1))
    if ed.cursor < ed.scroll:
        ed.scroll = ed.cursor
    elif ed.cursor >= ed.scroll + list_h:
        ed.scroll = ed.cursor - list_h + 1

    for offset, fld in enumerate(fields[ed.scroll : ed.scroll + list_h]):
        idx = ed.scroll + offset
        sel = idx == ed.cursor
        row_bg = c["bg_highlight"] if sel else c["bg"]
        row_fg = c["fg_bright"] if sel else c["fg"]
        val = _get_field_value(p, fld)
        is_color = fld.kind in ("color", "ansi")

        spans: list[Span] = [
            Span(" ❯ " if sel else "   ", fg=c["cyan"], bg=row_bg, bold=sel),
        ]
        if is_color and HEX_RE.match(val):
            spans.append(Span("██ ", fg=val, bg=row_bg))
        else:
            spans.append(Span("·· ", fg=c["fg_muted"], bg=row_bg))

        label_w = 17
        spans.append(Span(fld.label[:label_w].ljust(label_w), fg=row_fg, bg=row_bg, bold=sel))

        if sel and ed.editing_field:
            spans.append(Span(ed.edit_buffer, fg=c["yellow"], bg=c["bg_alt"], bold=True))
            spans.append(Span("▌", fg=c["cursor"], bg=c["bg_alt"]))
        else:
            val_fg = c["cyan"] if fld.kind == "variant" else (c["fg_emphasis"] if sel else c["fg_subtle"])
            spans.append(Span(val or "(empty)", fg=val_fg, bg=row_bg))
        lines.append(spans)

    while len(lines) < height - 2:
        lines.append([Span("", bg=c["bg"])])

    lines.append([Span("─" * width, fg=c["border"], bg=c["bg"])])
    if ed.confirm_discard:
        lines.append([Span(" Unsaved changes: [s] Save  [d] Discard  [Esc] Cancel", fg=c["yellow"], bg=c["bg_alt"], bold=True)])
    elif ed.edit_error:
        lines.append([Span(f" ! {ed.edit_error}", fg=c["red"], bg=c["bg"], bold=True)])
    elif ed.editing_field:
        lines.append([Span(" Type value (#rrggbb or text) • Enter Confirm • Esc Cancel", fg=c["cyan"], bg=c["bg"])])
    else:
        lines.append([Span(" Enter Edit • [/] Dark/Lighten • a Auto-derive • s Save • O nvim", fg=c["fg_muted"], bg=c["bg"])])

    return lines[:height]


def _overlay_modal(base_lines: list[str], cols: int, rows: int, modal_rows: list[list[Span]], border_fg: str, fg: str, bg: str) -> list[str]:
    """Overlay a centered modal onto rendered frame lines."""
    # For clean positioning without corrupting ANSI slices, render modal rows centered via cursor positioning.
    mh = len(modal_rows)
    mw = min(cols - 4, 62)
    top = max(2, (rows - mh) // 2)
    left = max(2, (cols - mw) // 2)
    out = list(base_lines)
    for i, mspans in enumerate(modal_rows):
        row_idx = top + i
        if 0 <= row_idx < rows:
            rendered = _render_spans(mspans, mw, fg, bg)
            out.append(f"\x1b[{row_idx + 1};{left + 1}H{rendered}")
    return out


def render_frame(app: AppState, cols: int, rows: int) -> str:
    """Render an entire TUI screen as a single synchronized ANSI frame."""
    cols = max(60, cols)
    rows = max(16, rows)

    chrome_p = app.active_palette()
    c = chrome_p.colors
    bg = c["bg"]
    fg = c["fg"]
    border_fg = c["border"]
    active_border = c["border_active"]

    preview_p = app.preview_palette()

    # Header bar (row 0)
    trans_txt = f"transparent {app.state.opacity:.2f}" if app.state.transparent else "opaque"
    live_txt = "LIVE ON" if app.live_sync else "LIVE OFF"
    header_spans = [
        Span(" ◆ Theme Studio ", fg=c["on_accent"], bg=c["cyan"], bold=True),
        Span(" ", bg=c["bg_alt"]),
        Span(f" {chrome_p.name} ", fg=c["fg_bright"], bg=c["bg_highlight"], bold=True),
        Span(f" [{chrome_p.variant}] ", fg=c["yellow"] if chrome_p.variant == "light" else c["fg_muted"], bg=c["bg_alt"]),
        Span(f" {trans_txt} ", fg=c["blue"], bg=c["bg_alt"]),
        Span(f" {live_txt} ", fg=c["on_accent"], bg=c["green"] if app.live_sync else c["fg_muted"], bold=True),
    ]
    if app.mode == "editor" and app.editor is not None and app.editor.dirty:
        header_spans.append(Span(" *UNSAVED ", fg=c["on_accent"], bg=c["orange"], bold=True))

    frame_lines: list[str] = []
    frame_lines.append(f"\x1b[1;1H{_render_spans(header_spans, cols, fg, c['bg_alt'])}")

    # Split body into left pane + right preview pane
    body_h = rows - 3  # 1 header + 2 footer
    left_w = max(32, min(46, cols // 2)) if app.mode == "editor" else max(32, min(46, int(cols * 0.41)))
    left_w = min(left_w, cols - 24)
    right_w = cols - left_w

    left_inner_w = left_w - 2
    right_inner_w = right_w - 2
    inner_h = max(4, body_h - 2)

    if app.mode == "editor" and app.editor is not None:
        left_title = [
            Span("─ Editing ", fg=c["cyan"], bg=bg, bold=True),
            Span(f"{app.editor.palette.name} ", fg=c["fg_bright"], bg=bg, bold=True),
        ]
        left_content = _build_editor_left(app, left_inner_w, inner_h, c)
        left_hint = [Span(" Tab Section ", fg=c["fg_muted"], bg=bg)]
        left_border = active_border
    else:
        items = app.filtered_names()
        cnt = len(items)
        pos = (app.cursor + 1) if cnt else 0
        left_title = [Span(f"─ Palettes ({pos}/{cnt}) ", fg=c["cyan"], bg=bg, bold=True)]
        left_content = _build_browse_left(app, left_inner_w, inner_h, c)
        scroll_tag = " ▲▼ " if cnt > inner_h else ""
        left_hint = [Span(f"{scroll_tag}/ Filter ", fg=c["fg_muted"], bg=bg)]
        left_border = active_border

    right_title = [
        Span("─ Live Preview ", fg=preview_p.colors["blue"], bg=preview_p.colors["bg"], bold=True),
    ]
    right_content = _build_preview_lines(preview_p, app.state, right_inner_w, inner_h, c)
    right_hint = [Span(f" {preview_p.colors['bg']} ", fg=preview_p.colors["fg_muted"], bg=preview_p.colors["bg"])]

    # Top borders
    l_top = _box_top(left_w, left_title, left_border, bg)
    r_top = _box_top(right_w, right_title, border_fg, preview_p.colors["bg"])
    frame_lines.append(f"\x1b[2;1H{_render_spans(l_top + r_top, cols, fg, bg)}")

    # Body rows
    for i in range(inner_h):
        l_row = _box_row(left_w, left_content[i], left_border, fg, bg)
        r_row = _box_row(right_w, right_content[i], border_fg, preview_p.colors["fg"], preview_p.colors["bg"])
        frame_lines.append(f"\x1b[{3 + i};1H{_render_spans(l_row + r_row, cols, fg, bg)}")

    # Bottom borders
    l_bot = _box_bottom(left_w, left_hint, left_border, bg)
    r_bot = _box_bottom(right_w, right_hint, border_fg, preview_p.colors["bg"])
    frame_lines.append(f"\x1b[{3 + inner_h};1H{_render_spans(l_bot + r_bot, cols, fg, bg)}")

    # Status line
    st_fg = c["green"] if app.status_kind == "ok" else (c["red"] if app.status_kind == "err" else c["fg_emphasis"])
    status_spans = [
        Span(" ● " if app.status_kind != "err" else " ! ", fg=st_fg, bg=bg, bold=True),
        Span(app.status_msg, fg=st_fg, bg=bg),
    ]
    frame_lines.append(f"\x1b[{rows - 1};1H{_render_spans(status_spans, cols, fg, bg)}")

    # Keybinding footer
    if app.mode == "editor":
        keys = [
            ("↑↓/jk", "Field"),
            ("Enter", "Edit"),
            ("[/]", "Shade"),
            ("a", "Auto-palette"),
            ("s", "Save+Apply"),
            ("O", "nvim"),
            ("Tab", "Section"),
            ("Esc", "Back"),
        ]
    else:
        keys = [
            ("↑↓/jk", "Move"),
            ("Enter", "Apply"),
            ("n", "New"),
            ("e", "Edit"),
            ("O", "nvim"),
            ("d", "Del"),
            ("/", "Filter"),
            ("t", "Transp"),
            ("+/-", "Opacity"),
            ("v", "Live"),
            ("u", "Undo"),
            ("q", "Quit"),
        ]
    footer_spans: list[Span] = [Span(" ", bg=c["bg_alt"])]
    for k, desc in keys:
        footer_spans.append(Span(f" {k} ", fg=c["on_accent"], bg=c["blue"], bold=True))
        footer_spans.append(Span(f" {desc} ", fg=c["fg_emphasis"], bg=c["bg_alt"]))
    frame_lines.append(f"\x1b[{rows};1H{_render_spans(footer_spans, cols, fg, c['bg_alt'])}")

    # Modals
    if app.mode == "new_modal" and app.new_form is not None:
        nf = app.new_form
        mw = min(cols - 4, 62)
        iw = mw - 2
        base_name = app.names[nf.base_idx % len(app.names)]
        m_rows: list[list[Span]] = [
            _box_top(mw, [Span("─ Create New Theme ", fg=c["cyan"], bg=c["bg_alt"], bold=True)], active_border, c["bg_alt"]),
            _box_row(mw, [Span(" ", bg=c["bg_alt"])], active_border, fg, c["bg_alt"]),
            _box_row(
                mw,
                [
                    Span("  Slug Name    : ", fg=c["fg_emphasis"], bg=c["bg_alt"]),
                    Span(nf.name, fg=c["fg_bright"], bg=c["bg_highlight"] if nf.focus == 0 else c["bg_alt"], bold=nf.focus == 0),
                    Span("▌" if nf.focus == 0 else "", fg=c["cursor"], bg=c["bg_highlight"]),
                ],
                active_border,
                fg,
                c["bg_alt"],
            ),
            _box_row(
                mw,
                [
                    Span("  Display Name : ", fg=c["fg_emphasis"], bg=c["bg_alt"]),
                    Span(nf.display_name, fg=c["fg_bright"], bg=c["bg_highlight"] if nf.focus == 1 else c["bg_alt"], bold=nf.focus == 1),
                    Span("▌" if nf.focus == 1 else "", fg=c["cursor"], bg=c["bg_highlight"]),
                ],
                active_border,
                fg,
                c["bg_alt"],
            ),
            _box_row(
                mw,
                [
                    Span("  Clone From   : ", fg=c["fg_emphasis"], bg=c["bg_alt"]),
                    Span(f"◀ {base_name} ▶", fg=c["cyan"], bg=c["bg_highlight"] if nf.focus == 2 else c["bg_alt"], bold=nf.focus == 2),
                ],
                active_border,
                fg,
                c["bg_alt"],
            ),
            _box_row(
                mw,
                [
                    Span("  Variant      : ", fg=c["fg_emphasis"], bg=c["bg_alt"]),
                    Span(f"◀ {nf.variant} ▶", fg=c["yellow"], bg=c["bg_highlight"] if nf.focus == 3 else c["bg_alt"], bold=nf.focus == 3),
                ],
                active_border,
                fg,
                c["bg_alt"],
            ),
            _box_row(
                mw,
                [Span(f"  {nf.error}" if nf.error else "  Tab/↑↓ Field • ←→ Cycle • Enter Open Editor • Esc Cancel", fg=c["red"] if nf.error else c["fg_muted"], bg=c["bg_alt"])],
                active_border,
                fg,
                c["bg_alt"],
            ),
            _box_bottom(mw, [], active_border, c["bg_alt"]),
        ]
        frame_lines = _overlay_modal(frame_lines, cols, rows, m_rows, active_border, fg, c["bg_alt"])
    elif app.mode == "confirm_delete" and app.delete_target:
        mw = min(cols - 4, 62)
        m_rows = [
            _box_top(mw, [Span("─ Confirm Delete ", fg=c["red"], bg=c["bg_alt"], bold=True)], c["red"], c["bg_alt"]),
            _box_row(mw, [Span(f"  Delete '{app.delete_target}.toml' permanently?", fg=c["fg_bright"], bg=c["bg_alt"], bold=True)], c["red"], fg, c["bg_alt"]),
            _box_row(mw, [Span("  Press [y] to confirm or [n/Esc] to cancel.", fg=c["fg_muted"], bg=c["bg_alt"])], c["red"], fg, c["bg_alt"]),
            _box_bottom(mw, [], c["red"], c["bg_alt"]),
        ]
        frame_lines = _overlay_modal(frame_lines, cols, rows, m_rows, c["red"], fg, c["bg_alt"])

    return "\x1b[?2026h" + "".join(frame_lines) + "\x1b[?2026l"


def _read_key(fd: int) -> str:
    """Read a single key or decoded escape sequence from raw stdin."""
    b = os.read(fd, 1)
    if not b:
        return ""
    if b == b"\x1b":
        # Briefly wait for trailing CSI/SS3 bytes
        r, _, _ = select.select([fd], [], [], 0.025)
        if not r:
            return "ESC"
        seq = b
        while True:
            r, _, _ = select.select([fd], [], [], 0.005)
            if not r:
                break
            chunk = os.read(fd, 16)
            if not chunk:
                break
            seq += chunk
            if len(seq) >= 3 and seq[-1:] in (b"A", b"B", b"C", b"D", b"F", b"H", b"Z", b"~"):
                break
        mapping = {
            b"\x1b[A": "UP",
            b"\x1b[B": "DOWN",
            b"\x1b[C": "RIGHT",
            b"\x1b[D": "LEFT",
            b"\x1b[H": "HOME",
            b"\x1b[1~": "HOME",
            b"\x1b[F": "END",
            b"\x1b[4~": "END",
            b"\x1b[5~": "PGUP",
            b"\x1b[6~": "PGDN",
            b"\x1b[3~": "DEL",
            b"\x1b[Z": "SHIFT_TAB",
        }
        return mapping.get(seq, "ESC")
    if b in (b"\r", b"\n"):
        return "ENTER"
    if b == b"\t":
        return "TAB"
    if b in (b"\x7f", b"\x08"):
        return "BACKSPACE"
    if b == b"\x13":
        return "CTRL_S"
    if b == b"\x03":
        return "CTRL_C"
    # Read UTF-8 multibyte if needed
    first = b[0]
    if first >= 0xC0:
        needed = 1 if first < 0xE0 else (2 if first < 0xF0 else 3)
        extra = b""
        for _ in range(needed):
            r, _, _ = select.select([fd], [], [], 0.01)
            if r:
                extra += os.read(fd, 1)
        return (b + extra).decode("utf-8", errors="replace")
    return b.decode("utf-8", errors="replace")


def _apply_state(app: AppState, next_state: ThemeState, label: str = "Switched") -> bool:
    t0 = time.monotonic()
    try:
        palette = apply_theme(next_state)
    except (ThemeError, ValueError, FileNotFoundError, OSError) as exc:
        app.status_msg = str(exc)
        app.status_kind = "err"
        return False
    ms = int((time.monotonic() - t0) * 1000)
    app.state = next_state
    app.palettes[palette.name] = palette
    app.status_msg = (
        f"{label}: {palette.name} "
        f"({'transparent' if next_state.transparent else 'opaque'} {next_state.opacity:.2f}) [{ms}ms]"
    )
    app.status_kind = "ok"
    return True


def _reload_palettes(app: AppState, prefer_name: str | None = None) -> None:
    app.names = list_palettes()
    app.palettes = {name: load_palette(name) for name in app.names}
    target = prefer_name or app.state.theme
    if target in app.names:
        app.cursor = app.names.index(target)


def _open_in_external_editor(app: AppState, target_path: Path, fd: int, old_termios: list) -> Palette | None:
    """Suspend TUI cleanly, launch $EDITOR on target_path, validate on return."""
    editor_cmd = os.environ.get("EDITOR") or shutil.which("nvim") or shutil.which("nano") or "vi"
    sys.stdout.write("\x1b[?25h\x1b[?1049l")
    sys.stdout.flush()
    termios.tcsetattr(fd, termios.TCSADRAIN, old_termios)
    try:
        subprocess.run([editor_cmd, str(target_path)], check=False)
    finally:
        tty.setraw(fd)
        sys.stdout.write("\x1b[?1049h\x1b[?25l")
        sys.stdout.flush()

    try:
        loaded = load_palette(target_path.stem)
        app.palettes[loaded.name] = loaded
        if loaded.name not in app.names:
            app.names = list_palettes()
        return loaded
    except (ThemeError, ValueError, FileNotFoundError, OSError) as exc:
        app.status_msg = f"Invalid palette after edit: {exc}"
        app.status_kind = "err"
        return None


def _handle_new_modal_key(app: AppState, key: str) -> None:
    nf = app.new_form
    assert nf is not None
    if key == "ESC":
        app.mode = "browse"
        app.new_form = None
        return
    if key in ("TAB", "DOWN"):
        nf.focus = (nf.focus + 1) % 4
        return
    if key in ("SHIFT_TAB", "UP"):
        nf.focus = (nf.focus - 1) % 4
        return
    if nf.focus == 2 and key in ("LEFT", "RIGHT"):
        delta = -1 if key == "LEFT" else 1
        nf.base_idx = (nf.base_idx + delta) % len(app.names)
        return
    if nf.focus == 3 and key in ("LEFT", "RIGHT", " "):
        nf.variant = "light" if nf.variant == "dark" else "dark"
        return
    if key == "ENTER":
        slug = nf.name.strip().lower().replace(" ", "-")
        if not slug or not THEME_NAME_RE.match(slug) or ".." in slug:
            nf.error = "Enter a valid slug (letters, digits, '-', '_')"
            nf.focus = 0
            return
        if slug in app.palettes:
            nf.error = f"'{slug}' already exists (press Esc and 'e' to edit)"
            nf.focus = 0
            return
        base_p = app.palettes[app.names[nf.base_idx % len(app.names)]]
        draft = Palette(
            name=slug,
            display_name=nf.display_name.strip() or slug.replace("-", " ").title(),
            variant=nf.variant,
            colors=dict(base_p.colors),
            ansi_normal=list(base_p.ansi_normal),
            ansi_bright=list(base_p.ansi_bright),
            tools=dict(base_p.tools),
        )
        app.editor = EditorState(palette=draft, is_new=True, dirty=True)
        app.new_form = None
        app.mode = "editor"
        app.status_msg = f"Editing draft '{slug}' — press 's' to save & apply"
        app.status_kind = "info"
        return
    if key == "BACKSPACE":
        nf.error = ""
        if nf.focus == 0 and nf.name:
            nf.name = nf.name[:-1]
            if not nf.display_touched:
                nf.display_name = nf.name.replace("-", " ").title()
        elif nf.focus == 1 and nf.display_name:
            nf.display_name = nf.display_name[:-1]
            nf.display_touched = True
        return
    if len(key) == 1 and key.isprintable():
        nf.error = ""
        if nf.focus == 0:
            ch = "-" if key == " " else key
            if re.match(r"^[a-zA-Z0-9._-]$", ch):
                nf.name += ch.lower()
                if not nf.display_touched:
                    nf.display_name = nf.name.replace("-", " ").title()
        elif nf.focus == 1:
            nf.display_name += key
            nf.display_touched = True


def _handle_editor_key(app: AppState, key: str, fd: int, old_termios: list) -> None:
    ed = app.editor
    assert ed is not None
    fields = _visible_editor_fields(ed)
    cur_field = fields[ed.cursor] if fields else None

    if ed.confirm_discard:
        if key in ("s", "S"):
            ed.confirm_discard = False
            _save_editor_palette(app)
            app.mode = "browse"
            app.editor = None
        elif key in ("d", "D", "y", "Y"):
            app.mode = "browse"
            app.editor = None
            app.status_msg = "Discarded unsaved draft edits"
            app.status_kind = "info"
        elif key in ("ESC", "c", "C", "n", "N"):
            ed.confirm_discard = False
        return

    if ed.editing_field and cur_field is not None:
        if key == "ESC":
            ed.editing_field = False
            ed.edit_buffer = ""
            ed.edit_error = ""
            return
        if key == "ENTER":
            try:
                _set_field_value(ed.palette, cur_field, ed.edit_buffer)
                ed.dirty = True
                ed.editing_field = False
                ed.edit_buffer = ""
                ed.edit_error = ""
                app.status_msg = f"Updated {cur_field.label}"
                app.status_kind = "info"
            except ThemeError as exc:
                ed.edit_error = str(exc)
            return
        if key == "BACKSPACE":
            ed.edit_buffer = ed.edit_buffer[:-1]
            ed.edit_error = ""
            return
        if len(key) == 1 and key.isprintable():
            ed.edit_buffer += key
            ed.edit_error = ""
            return
        return

    if key in ("ESC", "q"):
        if ed.dirty:
            ed.confirm_discard = True
        else:
            app.mode = "browse"
            app.editor = None
        return
    if key == "TAB":
        ed.section_idx = (ed.section_idx + 1) % len(EDITOR_SECTIONS)
        ed.cursor = 0
        ed.scroll = 0
        return
    if key == "SHIFT_TAB":
        ed.section_idx = (ed.section_idx - 1) % len(EDITOR_SECTIONS)
        ed.cursor = 0
        ed.scroll = 0
        return
    if key in ("DOWN", "j") and fields:
        ed.cursor = (ed.cursor + 1) % len(fields)
        return
    if key in ("UP", "k") and fields:
        ed.cursor = (ed.cursor - 1) % len(fields)
        return
    if key == "PGDN" and fields:
        ed.cursor = min(len(fields) - 1, ed.cursor + 8)
        return
    if key == "PGUP" and fields:
        ed.cursor = max(0, ed.cursor - 8)
        return
    if key in ("HOME", "g"):
        ed.cursor = 0
        return
    if key in ("END", "G") and fields:
        ed.cursor = len(fields) - 1
        return
    if key in ("ENTER", " ") and cur_field is not None:
        if cur_field.kind == "variant":
            ed.palette = Palette(
                name=ed.palette.name,
                display_name=ed.palette.display_name,
                variant="light" if ed.palette.variant == "dark" else "dark",
                colors=dict(ed.palette.colors),
                ansi_normal=list(ed.palette.ansi_normal),
                ansi_bright=list(ed.palette.ansi_bright),
                tools=dict(ed.palette.tools),
            )
            ed.dirty = True
            app.status_msg = f"Variant set to {ed.palette.variant}"
            app.status_kind = "info"
        else:
            ed.editing_field = True
            ed.edit_buffer = _get_field_value(ed.palette, cur_field)
            ed.edit_error = ""
        return
    if key in ("[", "]") and cur_field is not None and cur_field.kind in ("color", "ansi"):
        cur_val = _get_field_value(ed.palette, cur_field)
        new_val = _nudge_hex(cur_val, -0.06 if key == "[" else 0.06)
        _set_field_value(ed.palette, cur_field, new_val)
        ed.dirty = True
        app.status_msg = f"{cur_field.label}: {cur_val} -> {new_val}"
        app.status_kind = "info"
        return
    if key == "a":
        ed.palette = derive_palette_colors(ed.palette)
        ed.dirty = True
        app.status_msg = "Auto-derived surfaces, borders, and ANSI 0-15 from bg/fg/accents"
        app.status_kind = "ok"
        return
    if key in ("s", "CTRL_S"):
        _save_editor_palette(app)
        return
    if key == "O":
        path = save_palette(ed.palette)
        ed.dirty = False
        reloaded = _open_in_external_editor(app, path, fd, old_termios)
        if reloaded is not None:
            ed.palette = copy.deepcopy(reloaded)
            ed.is_new = False
            next_state = ThemeState(theme=reloaded.name, transparent=app.state.transparent, opacity=app.state.opacity)
            _apply_state(app, next_state, label="Saved & applied")
            _reload_palettes(app, prefer_name=reloaded.name)
        return


def _save_editor_palette(app: AppState) -> None:
    ed = app.editor
    assert ed is not None
    try:
        save_palette(ed.palette)
    except (ThemeError, ValueError, OSError) as exc:
        app.status_msg = str(exc)
        app.status_kind = "err"
        return
    ed.dirty = False
    ed.is_new = False
    _reload_palettes(app, prefer_name=ed.palette.name)
    next_state = ThemeState(theme=ed.palette.name, transparent=app.state.transparent, opacity=app.state.opacity)
    _apply_state(app, next_state, label="Saved & applied")


def _handle_browse_key(app: AppState, key: str, fd: int, old_termios: list) -> bool:
    """Handle keys in palette list mode. Return False to exit TUI."""
    if app.filter_mode:
        if key in ("ESC", "ENTER"):
            app.filter_mode = False
            if key == "ESC":
                app.filter_text = ""
                app.cursor = 0
            return True
        if key == "BACKSPACE":
            app.filter_text = app.filter_text[:-1]
            app.cursor = 0
            return True
        if len(key) == 1 and key.isprintable():
            app.filter_text += key
            app.cursor = 0
            return True
        return True

    items = app.filtered_names()
    if key in ("q", "CTRL_C"):
        return False
    if key == "ESC":
        if app.filter_text:
            app.filter_text = ""
            app.cursor = 0
        return True
    if key == "/":
        app.filter_mode = True
        return True
    if key in ("DOWN", "j") and items:
        app.cursor = (app.cursor + 1) % len(items)
        if app.live_sync:
            app.pending_apply_at = time.monotonic() + 0.12
        return True
    if key in ("UP", "k") and items:
        app.cursor = (app.cursor - 1) % len(items)
        if app.live_sync:
            app.pending_apply_at = time.monotonic() + 0.12
        return True
    if key == "PGDN" and items:
        app.cursor = min(len(items) - 1, app.cursor + 8)
        if app.live_sync:
            app.pending_apply_at = time.monotonic() + 0.12
        return True
    if key == "PGUP" and items:
        app.cursor = max(0, app.cursor - 8)
        if app.live_sync:
            app.pending_apply_at = time.monotonic() + 0.12
        return True
    if key in ("HOME", "g") and items:
        app.cursor = 0
        if app.live_sync:
            app.pending_apply_at = time.monotonic() + 0.12
        return True
    if key in ("END", "G") and items:
        app.cursor = len(items) - 1
        if app.live_sync:
            app.pending_apply_at = time.monotonic() + 0.12
        return True
    if key == "ENTER" and items:
        app.pending_apply_at = None
        sel = app.selected_name()
        if sel:
            _apply_state(app, ThemeState(theme=sel, transparent=app.state.transparent, opacity=app.state.opacity), label="Applied")
        return True
    if key == "v":
        app.live_sync = not app.live_sync
        app.pending_apply_at = None
        app.status_msg = f"Live terminal sync {'ON' if app.live_sync else 'OFF'}"
        app.status_kind = "info"
        return True
    if key == "t":
        app.pending_apply_at = None
        next_state = ThemeState(theme=app.state.theme, transparent=not app.state.transparent, opacity=app.state.opacity)
        _apply_state(app, next_state, label="Transparency toggled")
        return True
    if key in ("+", "=", "-"):
        app.pending_apply_at = None
        delta = -0.05 if key == "-" else 0.05
        next_op = round(max(0.10, min(1.00, app.state.opacity + delta)), 2)
        next_state = ThemeState(theme=app.state.theme, transparent=True if next_op < 1.0 else app.state.transparent, opacity=next_op)
        _apply_state(app, next_state, label="Opacity updated")
        return True
    if key == "u":
        app.pending_apply_at = None
        if _apply_state(app, app.initial_state, label="Reverted"):
            _reload_palettes(app, prefer_name=app.initial_state.theme)
        return True
    if key == "n":
        app.pending_apply_at = None
        sel = app.selected_name() or app.state.theme
        base_idx = app.names.index(sel) if sel in app.names else 0
        app.new_form = NewThemeForm(base_idx=base_idx, variant=app.palettes[sel].variant)
        app.mode = "new_modal"
        return True
    if key == "e" and items:
        app.pending_apply_at = None
        sel = app.selected_name()
        if sel:
            src = app.palettes[sel]
            draft = Palette(
                name=src.name,
                display_name=src.display_name,
                variant=src.variant,
                colors=dict(src.colors),
                ansi_normal=list(src.ansi_normal),
                ansi_bright=list(src.ansi_bright),
                tools=dict(src.tools),
            )
            app.editor = EditorState(palette=draft, is_new=False, dirty=False)
            app.mode = "editor"
            app.status_msg = f"Editing '{sel}' — Enter to edit field, s to save & apply"
            app.status_kind = "info"
        return True
    if key == "O" and items:
        app.pending_apply_at = None
        sel = app.selected_name()
        if sel:
            loaded = _open_in_external_editor(app, PALETTES_DIR / f"{sel}.toml", fd, old_termios)
            if loaded is not None:
                _reload_palettes(app, prefer_name=loaded.name)
                _apply_state(app, ThemeState(theme=loaded.name, transparent=app.state.transparent, opacity=app.state.opacity), label="Updated")
        return True
    if key == "d" and items:
        app.pending_apply_at = None
        sel = app.selected_name()
        if len(app.names) <= 1:
            app.status_msg = "Cannot delete the last remaining theme."
            app.status_kind = "err"
            return True
        if sel:
            app.delete_target = sel
            app.mode = "confirm_delete"
        return True

    return True


def _handle_delete_modal_key(app: AppState, key: str) -> None:
    target = app.delete_target
    if key in ("y", "Y") and target:
        path = PALETTES_DIR / f"{target}.toml"
        if path.exists():
            path.unlink()
        app.mode = "browse"
        app.delete_target = None
        remaining = list_palettes()
        fallback = remaining[0]
        if app.state.theme == target:
            _reload_palettes(app, prefer_name=fallback)
            _apply_state(app, ThemeState(theme=fallback, transparent=app.state.transparent, opacity=app.state.opacity), label="Deleted & switched")
        else:
            _reload_palettes(app, prefer_name=app.state.theme)
            app.status_msg = f"Deleted '{target}'"
            app.status_kind = "info"
        return
    if key in ("n", "N", "ESC"):
        app.mode = "browse"
        app.delete_target = None


def run_tui() -> int:
    """Run the interactive Theme Studio TUI."""
    if not sys.stdin.isatty() or not sys.stdout.isatty():
        raise ThemeError("Theme Studio TUI requires an interactive terminal (TTY).")

    app = load_app_state()
    fd = sys.stdin.fileno()
    old_termios = termios.tcgetattr(fd)
    resized = True

    def on_winch(_signum: int, _frame: object) -> None:
        nonlocal resized
        resized = True

    prev_winch = signal.signal(signal.SIGWINCH, on_winch)

    try:
        tty.setraw(fd)
        sys.stdout.write("\x1b[?1049h\x1b[?25l\x1b[2J")
        sys.stdout.flush()

        needs_redraw = True
        running = True
        while running:
            if resized:
                resized = False
                needs_redraw = True

            if app.pending_apply_at is not None and time.monotonic() >= app.pending_apply_at:
                app.pending_apply_at = None
                sel = app.selected_name()
                if sel and sel != app.state.theme:
                    _apply_state(app, ThemeState(theme=sel, transparent=app.state.transparent, opacity=app.state.opacity), label="Live")
                needs_redraw = True

            if needs_redraw:
                size = shutil.get_terminal_size((100, 30))
                frame = render_frame(app, size.columns, size.lines)
                sys.stdout.write(frame)
                sys.stdout.flush()
                needs_redraw = False

            timeout = 0.04 if app.pending_apply_at is not None else 0.25
            r, _, _ = select.select([fd], [], [], timeout)
            if not r:
                continue

            key = _read_key(fd)
            if not key:
                continue

            if app.mode == "new_modal":
                _handle_new_modal_key(app, key)
            elif app.mode == "editor":
                _handle_editor_key(app, key, fd, old_termios)
            elif app.mode == "confirm_delete":
                _handle_delete_modal_key(app, key)
            else:
                running = _handle_browse_key(app, key, fd, old_termios)
            needs_redraw = True
    finally:
        signal.signal(signal.SIGWINCH, prev_winch)
        termios.tcsetattr(fd, termios.TCSADRAIN, old_termios)
        sys.stdout.write("\x1b[0m\x1b[?25h\x1b[?1049l")
        sys.stdout.flush()

    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(run_tui())
    except (ThemeError, ValueError, FileNotFoundError, OSError) as exc:
        print(f"Error: {exc}", file=sys.stderr)
        raise SystemExit(1)
