#!/usr/bin/env python3
"""Unified multi-theme generator and switcher for ~/.config."""

from __future__ import annotations

import argparse
import difflib
import math
import os
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

CONFIG_ROOT = Path(__file__).resolve().parent.parent
THEMES_DIR = Path(__file__).resolve().parent
PALETTES_DIR = THEMES_DIR / "palettes"
CURRENT_FILE = THEMES_DIR / "current.toml"

HEX_RE = re.compile(r"^#[0-9a-fA-F]{6}$")
THEME_NAME_RE = re.compile(r"^[a-zA-Z0-9][a-zA-Z0-9._-]*$")


class ThemeError(Exception):
    """User-facing error raised for invalid theme inputs or configs."""

REQUIRED_COLORS = (
    "bg",
    "bg_alt",
    "bg_highlight",
    "bg_crust",
    "fg",
    "fg_emphasis",
    "fg_bright",
    "fg_muted",
    "fg_subtle",
    "on_accent",
    "cursor",
    "cursor_text",
    "selection_bg",
    "selection_fg",
    "border",
    "border_active",
    "red",
    "orange",
    "yellow",
    "green",
    "cyan",
    "blue",
    "violet",
    "magenta",
)


@dataclass(frozen=True)
class ThemeState:
    """Active global theme state stored in themes/current.toml."""

    theme: str
    transparent: bool
    opacity: float

    def __post_init__(self) -> None:
        if not math.isfinite(self.opacity) or not (0.1 <= self.opacity <= 1.0):
            raise ThemeError(f"Opacity must be between 0.1 and 1.0, got {self.opacity!r}")


@dataclass(frozen=True)
class Palette:
    """Validated canonical theme palette."""

    name: str
    display_name: str
    variant: str
    colors: dict[str, str]
    ansi_normal: list[str]
    ansi_bright: list[str]
    tools: dict[str, str]


def _validate_hex(value: object, label: str) -> str:
    if not isinstance(value, str) or not HEX_RE.match(value):
        raise ThemeError(f"Invalid hex color for {label}: {value!r}")
    return value.lower()


def _require_table(data: dict[str, object], key: str, path: Path) -> dict[str, object]:
    val = data.get(key)
    if val is None:
        return {}
    if not isinstance(val, dict):
        raise ThemeError(f"{path}: [{key}] must be a TOML table")
    return val


def _suggest_palette(name: str, palettes: list[str]) -> str | None:
    if not palettes:
        return None
    norm = lambda s: re.sub(r"[-_]", "", s.lower())
    norm_map = {norm(p): p for p in palettes}
    if norm(name) in norm_map:
        return norm_map[norm(name)]
    matches = difflib.get_close_matches(name.lower(), palettes, n=1, cutoff=0.5)
    if matches:
        return matches[0]
    norm_matches = difflib.get_close_matches(norm(name), list(norm_map.keys()), n=1, cutoff=0.5)
    return norm_map[norm_matches[0]] if norm_matches else None


def load_palette(name: str) -> Palette:
    """Load and validate a palette TOML file by name."""
    clean_name = name[:-5] if name.endswith(".toml") else name
    if not THEME_NAME_RE.match(clean_name) or ".." in clean_name:
        available = ", ".join(list_palettes()) or "(none)"
        raise ThemeError(f"Invalid theme name {name!r}. Available themes: {available}")

    path = PALETTES_DIR / f"{clean_name}.toml"
    if not path.is_file():
        palettes = list_palettes()
        available = ", ".join(palettes) or "(none)"
        suggestion = _suggest_palette(clean_name, palettes)
        hint = f" Did you mean '{suggestion}'?" if suggestion else ""
        raise ThemeError(f"Unknown theme '{clean_name}'.{hint}\nAvailable themes: {available}")

    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as exc:
        raise ThemeError(f"Malformed TOML in {path}: {exc}") from exc

    meta = _require_table(data, "meta", path)
    colors_raw = _require_table(data, "colors", path)
    ansi_raw = _require_table(data, "ansi", path)
    tools_raw = _require_table(data, "tools", path)

    variant = meta.get("variant")
    if variant not in ("dark", "light"):
        raise ThemeError(f"{path}: meta.variant must be 'dark' or 'light', got {variant!r}")

    colors = {key: _validate_hex(colors_raw.get(key), f"{clean_name}.colors.{key}") for key in REQUIRED_COLORS}

    normal = ansi_raw.get("normal")
    bright = ansi_raw.get("bright")
    if not isinstance(normal, list) or len(normal) != 8:
        raise ThemeError(f"{path}: ansi.normal must be a list of 8 hex colors")
    if not isinstance(bright, list) or len(bright) != 8:
        raise ThemeError(f"{path}: ansi.bright must be a list of 8 hex colors")

    ansi_normal = [_validate_hex(c, f"{clean_name}.ansi.normal[{i}]") for i, c in enumerate(normal)]
    ansi_bright = [_validate_hex(c, f"{clean_name}.ansi.bright[{i}]") for i, c in enumerate(bright)]

    return Palette(
        name=str(meta.get("name", clean_name)),
        display_name=str(meta.get("display_name", clean_name)),
        variant=variant,
        colors=colors,
        ansi_normal=ansi_normal,
        ansi_bright=ansi_bright,
        tools={str(k): str(v) for k, v in tools_raw.items()},
    )


def list_palettes() -> list[str]:
    """Return sorted theme names discovered under themes/palettes/."""
    if not PALETTES_DIR.is_dir():
        return []
    return sorted(p.stem for p in PALETTES_DIR.glob("*.toml"))


def load_state() -> ThemeState:
    """Load the active theme state from themes/current.toml."""
    if not CURRENT_FILE.is_file():
        return ThemeState(theme="solarized-osaka", transparent=False, opacity=0.95)
    try:
        data = tomllib.loads(CURRENT_FILE.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as exc:
        raise ThemeError(f"Malformed TOML in {CURRENT_FILE}: {exc}") from exc

    raw_theme = data.get("theme", "solarized-osaka")
    if not isinstance(raw_theme, str):
        raise ThemeError(f"{CURRENT_FILE}: 'theme' must be a string")

    raw_transparent = data.get("transparent", False)
    if not isinstance(raw_transparent, bool):
        raise ThemeError(f"{CURRENT_FILE}: 'transparent' must be a boolean")

    raw_opacity = data.get("opacity", 0.95)
    if isinstance(raw_opacity, bool) or not isinstance(raw_opacity, (int, float)):
        raise ThemeError(f"{CURRENT_FILE}: 'opacity' must be a number between 0.1 and 1.0")

    return ThemeState(theme=raw_theme, transparent=raw_transparent, opacity=float(raw_opacity))


def save_state(state: ThemeState, dry_run: bool = False) -> None:
    """Persist the active theme state to themes/current.toml."""
    content = (
        f'theme = "{state.theme}"\n'
        f"transparent = {'true' if state.transparent else 'false'}\n"
        f"opacity = {state.opacity:.2f}\n"
    )
    _write_text(CURRENT_FILE, content, dry_run=dry_run)


def _write_text(path: Path, content: str, dry_run: bool = False) -> None:
    if dry_run:
        print(f"[dry-run] write {path}")
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")


def _effective_opacity(state: ThemeState) -> float:
    return state.opacity if state.transparent else 1.0


def _replace_toml_sections(text: str, replacements: dict[str, str]) -> str:
    """Replace top-level TOML [section] blocks while preserving all other sections and comments."""
    section_re = re.compile(r"^\[([^\[\]\n]+)\]\s*$", re.MULTILINE)
    matches = list(section_re.finditer(text))
    if not matches:
        suffix = "\n".join(block.strip() for block in replacements.values())
        return f"{text.rstrip()}\n\n{suffix}\n"

    chunks: list[str] = [text[: matches[0].start()]]
    seen: set[str] = set()

    for idx, match in enumerate(matches):
        name = match.group(1).strip()
        end = matches[idx + 1].start() if idx + 1 < len(matches) else len(text)
        if name in replacements:
            if name not in seen:
                chunks.append(replacements[name].rstrip() + "\n\n")
                seen.add(name)
        else:
            chunks.append(text[match.start() : end])

    for name, block in replacements.items():
        if name not in seen:
            chunks.append("\n" + block.rstrip() + "\n")

    return "".join(chunks).rstrip() + "\n"


def render_alacritty(palette: Palette, state: ThemeState) -> str:
    c = palette.colors
    n = palette.ansi_normal
    b = palette.ansi_bright
    opacity = _effective_opacity(state)
    return f"""# Generated by themes/apply.py for "{palette.name}" — do not edit manually.

[window]
opacity = {opacity:.2f}

[colors.primary]
background = "{c['bg']}"
foreground = "{c['fg']}"

[colors.cursor]
text = "{c['cursor_text']}"
cursor = "{c['cursor']}"

[colors.selection]
text = "{c['selection_fg']}"
background = "{c['selection_bg']}"

[colors.normal]
black = "{n[0]}"
red = "{n[1]}"
green = "{n[2]}"
yellow = "{n[3]}"
blue = "{n[4]}"
magenta = "{n[5]}"
cyan = "{n[6]}"
white = "{n[7]}"

[colors.bright]
black = "{b[0]}"
red = "{b[1]}"
green = "{b[2]}"
yellow = "{b[3]}"
blue = "{b[4]}"
magenta = "{b[5]}"
cyan = "{b[6]}"
white = "{b[7]}"
"""


def render_wezterm(palette: Palette, state: ThemeState) -> str:
    c = palette.colors
    n = ", ".join(f'"{x}"' for x in palette.ansi_normal)
    b = ", ".join(f'"{x}"' for x in palette.ansi_bright)
    opacity = _effective_opacity(state)
    return f"""-- Generated by themes/apply.py for "{palette.name}" — do not edit manually.
return {{
\topacity = {opacity:.2f},
\tcolors = {{
\t\tforeground = "{c['fg']}",
\t\tbackground = "{c['bg']}",
\t\tcursor_bg = "{c['cursor']}",
\t\tcursor_fg = "{c['cursor_text']}",
\t\tcursor_border = "{c['cursor']}",
\t\tselection_bg = "{c['selection_bg']}",
\t\tselection_fg = "{c['selection_fg']}",
\t\tansi = {{ {n} }},
\t\tbrights = {{ {b} }},
\t\ttab_bar = {{
\t\t\tbackground = "{c['bg_crust']}",
\t\t\tactive_tab = {{
\t\t\t\tbg_color = "{c['bg_alt']}",
\t\t\t\tfg_color = "{c['cyan']}",
\t\t\t\tintensity = "Bold",
\t\t\t}},
\t\t\tinactive_tab = {{
\t\t\t\tbg_color = "{c['bg_crust']}",
\t\t\t\tfg_color = "{c['fg_muted']}",
\t\t\t}},
\t\t\tinactive_tab_hover = {{
\t\t\t\tbg_color = "{c['bg_alt']}",
\t\t\t\tfg_color = "{c['fg_emphasis']}",
\t\t\t}},
\t\t\tnew_tab = {{
\t\t\t\tbg_color = "{c['bg_crust']}",
\t\t\t\tfg_color = "{c['fg_muted']}",
\t\t\t}},
\t\t}},
\t}},
}}
"""


def render_tmux(palette: Palette, state: ThemeState) -> str:
    c = palette.colors
    pane_bg = "default" if state.transparent else c["bg"]
    status_bg = "default" if state.transparent else c["bg"]
    active_left_cap = (
        f"#[fg={c['bg_alt']},bg=default,nobold,nounderscore,noitalics]"
        if state.transparent
        else f"#[fg={c['bg']},bg={c['bg_alt']},nobold,nounderscore,noitalics]"
    )
    return f"""# vim: ft=tmux
# Generated by themes/apply.py for "{palette.name}" — do not edit manually.

set -g mode-style "fg={c['on_accent']},bg={c['yellow']}"

set -g message-style "fg={c['fg_bright']},bg={c['bg_alt']}"
set -g message-command-style "fg={c['fg_bright']},bg={c['bg_highlight']}"

set -g pane-border-style "fg={c['border']}"
set -g pane-active-border-style "fg={c['border_active']}"

set -g window-style "fg={c['fg_muted']},bg={pane_bg}"
set -g window-active-style "fg={c['fg']},bg={pane_bg}"

set-option -g display-panes-active-colour "{c['yellow']}"
set-option -g display-panes-colour "{c['fg_muted']}"
set-window-option -g clock-mode-colour "{c['green']}"

set -g status on
set -g status-interval 1
set -g status-justify left
set -g status-style "fg={c['fg_muted']},bg={status_bg}"

set -g status-left-length 100
set -g status-right-length 100
set -g status-left-style NONE
set -g status-right-style NONE

set -g status-left "\\
#[fg={c['on_accent']},bg={c['cyan']},bold] #S \\
#[fg={c['cyan']},bg={c['bg_alt']},nobold,nounderscore,noitalics]\\
#[fg={c['fg_emphasis']},bg={c['bg_alt']}] #(whoami) \\
#[fg={c['bg_alt']},bg={status_bg},nobold,nounderscore,noitalics]\\
"

set -g status-right "\\
#[fg={c['bg_alt']},bg={status_bg},nobold,nounderscore,noitalics]\\
#[fg={c['fg_emphasis']},bg={c['bg_alt']}] %H:%M \\
#[fg={c['blue']},bg={c['bg_alt']},nobold,nounderscore,noitalics]\\
#[fg={c['on_accent']},bg={c['blue']},bold] #h \\
"

setw -g window-status-activity-style "bold,fg={c['cyan']},bg={status_bg}"
setw -g window-status-bell-style "bold,fg={c['red']},bg={status_bg}"
setw -g window-status-separator ""
setw -g window-status-style "NONE,fg={c['fg_muted']},bg={status_bg}"
setw -g window-status-current-style "NONE,fg={c['fg']},bg={status_bg}"

setw -g window-status-format "\\
#[fg={c['fg_muted']},bg={status_bg},nobold,nounderscore,noitalics] #I  #{{b:pane_current_path}} "

setw -g window-status-current-format "\\
{active_left_cap}\\
#[fg={c['yellow']},bg={c['bg_alt']},bold,nounderscore] #I \\
#[fg={c['bg_alt']},bg={c['yellow']},nobold,nounderscore,noitalics]\\
#[fg={c['on_accent']},bg={c['yellow']},bold,nounderscore] #{{b:pane_current_path}} \\
#[fg={c['yellow']},bg={status_bg},nobold,nounderscore,noitalics]"
"""


def render_nvim(palette: Palette, state: ThemeState) -> str:
    c = palette.colors
    n = palette.ansi_normal
    b = palette.ansi_bright
    color_lines = "\n".join(f'\t\t{k} = "{v}",' for k, v in c.items())
    ansi_lines = [f'\t\t[{i}] = "{col}",' for i, col in enumerate(n + b)]
    nvim_plugin = palette.tools.get("nvim_plugin", "")
    nvim_colorscheme = palette.tools.get("nvim_colorscheme", "custom")
    return f"""-- Generated by themes/apply.py for "{palette.name}" — do not edit manually.
return {{
\tname = "{palette.name}",
\tdisplay_name = "{palette.display_name}",
\tvariant = "{palette.variant}",
\ttransparent = {'true' if state.transparent else 'false'},
\tnvim_plugin = "{nvim_plugin}",
\tnvim_colorscheme = "{nvim_colorscheme}",
\tcolors = {{
{color_lines}
\t}},
\tansi = {{
{chr(10).join(ansi_lines)}
\t}},
}}
"""


def render_starship(palette: Palette, base_path: Path) -> str:
    c = palette.colors
    base_text = base_path.read_text(encoding="utf-8")
    # Strip any schema line from base so schema + palette sit cleanly at the top.
    lines = [line for line in base_text.splitlines() if not line.startswith('"$schema"')]
    body = "\n".join(lines).lstrip()

    header = f""""$schema" = 'https://starship.rs/config-schema.json'
# Generated by themes/apply.py for "{palette.name}" — edit starship/base.toml instead.

palette = "current"

[palettes.current]
bg = "{c['bg']}"
bg_alt = "{c['bg_alt']}"
fg = "{c['fg']}"
fg_emphasis = "{c['fg_emphasis']}"
fg_bright = "{c['fg_bright']}"
fg_muted = "{c['fg_muted']}"
on_accent = "{c['on_accent']}"
red = "{c['red']}"
orange = "{c['orange']}"
yellow = "{c['yellow']}"
green = "{c['green']}"
cyan = "{c['cyan']}"
blue = "{c['blue']}"
violet = "{c['violet']}"
purple = "{c['violet']}"
magenta = "{c['magenta']}"
white = "{c['fg_bright']}"
black = "{c['bg_alt']}"

"""
    return header + body + "\n"


def render_superfile_theme(palette: Palette) -> str:
    c = palette.colors
    syntax = palette.tools.get("superfile_syntax", "solarized-dark")
    return f"""# Generated by themes/apply.py for "{palette.name}" — do not edit manually.

code_syntax_highlight = "{syntax}"

full_screen_fg = "{c['fg_emphasis']}"
full_screen_bg = "{c['bg']}"

gradient_color = ["{c['blue']}", "{c['violet']}"]
directory_icon_color = "{c['cyan']}"

file_panel_fg = "{c['fg_emphasis']}"
file_panel_bg = "{c['bg']}"
file_panel_border = "{c['border']}"
file_panel_border_active = "{c['border_active']}"
file_panel_top_directory_icon = "{c['cyan']}"
file_panel_top_path = "{c['blue']}"
file_panel_item_selected_fg = "{c['cyan']}"
file_panel_item_selected_bg = "{c['bg_highlight']}"

footer_fg = "{c['fg_emphasis']}"
footer_bg = "{c['bg']}"
footer_border = "{c['border']}"
footer_border_active = "{c['cyan']}"

sidebar_fg = "{c['fg_emphasis']}"
sidebar_bg = "{c['bg']}"
sidebar_title = "{c['cyan']}"
sidebar_border = "{c['bg_alt']}"
sidebar_border_active = "{c['red']}"
sidebar_item_selected_fg = "{c['cyan']}"
sidebar_item_selected_bg = "{c['bg_highlight']}"
sidebar_divider = "{c['border']}"

modal_fg = "{c['fg_emphasis']}"
modal_bg = "{c['bg']}"
modal_border_active = "{c['cyan']}"
modal_cancel_fg = "{c['on_accent']}"
modal_cancel_bg = "{c['orange']}"
modal_confirm_fg = "{c['on_accent']}"
modal_confirm_bg = "{c['green']}"

help_menu_hotkey = "{c['blue']}"
help_menu_title = "{c['cyan']}"

cursor = "{c['yellow']}"
correct = "{c['green']}"
error = "{c['red']}"
hint = "{c['blue']}"
cancel = "{c['orange']}"
"""


def render_k9s_skin(palette: Palette, state: ThemeState) -> str:
    c = palette.colors
    bg = '"default"' if state.transparent else f'"{c["bg"]}"'
    return f"""# Generated by themes/apply.py for "{palette.name}" — do not edit manually.
k9s:
  body:
    fgColor: "{c['fg']}"
    bgColor: {bg}
    logoColor: "{c['blue']}"

  info:
    fgColor: "{c['fg']}"
    sectionColor: "{c['cyan']}"

  frame:
    border:
      fgColor: "{c['border']}"
      focusColor: "{c['border_active']}"

    menu:
      fgColor: "{c['fg_emphasis']}"
      keyColor: "{c['yellow']}"
      numKeyColor: "{c['violet']}"

    crumbs:
      fgColor: "{c['fg_bright']}"
      bgColor: "{c['bg_alt']}"
      activeColor: "{c['blue']}"

    status:
      newColor: "{c['green']}"
      modifyColor: "{c['cyan']}"
      addColor: "{c['yellow']}"
      errorColor: "{c['red']}"
      highlightColor: "{c['blue']}"
      killColor: "{c['fg_muted']}"
      completedColor: "{c['fg_muted']}"

    title:
      fgColor: "{c['fg']}"
      bgColor: {bg}
      highlightColor: "{c['cyan']}"
      counterColor: "{c['violet']}"
      filterColor: "{c['fg_muted']}"

  views:
    table:
      fgColor: "{c['fg_emphasis']}"
      bgColor: {bg}
      cursorColor: "{c['blue']}"

      header:
        fgColor: "{c['fg_bright']}"
        bgColor: "{c['bg_alt']}"
        sorterColor: "{c['yellow']}"

    yaml:
      keyColor: "{c['orange']}"
      colonColor: "{c['cyan']}"
      valueColor: "{c['fg']}"

    logs:
      fgColor: "{c['fg_bright']}"
      bgColor: {bg}
"""


def render_sofka_sections(palette: Palette, state: ThemeState) -> dict[str, str]:
    c = palette.colors
    skin_name = palette.tools.get("sofka_skin", "solarized-dark")
    bg_enabled = "false" if state.transparent else "true"
    skin = f"""[skin]
name = "{skin_name}"
background = {bg_enabled}"""
    skin_colors = f"""[skin.colors]
base      = "{c['bg']}"
mantle    = "{c['bg_alt']}"
crust     = "{c['bg_crust']}"

text      = "{c['fg']}"
dim       = "{c['fg_muted']}"
overlay0  = "{c['fg_subtle']}"
overlay1  = "{c['fg']}"

red       = "{c['red']}"
maroon    = "{c['orange']}"
peach     = "{c['orange']}"
yellow    = "{c['yellow']}"
green     = "{c['green']}"
teal      = "{c['cyan']}"
sapphire  = "{c['cyan']}"
blue      = "{c['blue']}"
lavender  = "{c['blue']}"
mauve     = "{c['violet']}"
pink      = "{c['magenta']}"
rosewater = "{c['fg_bright']}"
flamingo  = "{c['fg_bright']}" """.rstrip()
    return {"skin": skin, "skin.colors": skin_colors}


def update_superfile_config(config_path: Path, state: ThemeState, dry_run: bool) -> None:
    text = config_path.read_text(encoding="utf-8")
    text, n1 = re.subn(r'(?m)^theme\s*=.*$', 'theme = "current"', text)
    if n1 == 0:
        raise ValueError(f"Could not find 'theme =' key in {config_path}")
    t_val = "true" if state.transparent else "false"
    text, n2 = re.subn(r"(?m)^transparent_background\s*=.*$", f"transparent_background = {t_val}", text)
    if n2 == 0:
        raise ValueError(f"Could not find 'transparent_background =' key in {config_path}")
    _write_text(config_path, text, dry_run=dry_run)


def update_k9s_config(config_path: Path, dry_run: bool) -> None:
    text = config_path.read_text(encoding="utf-8")
    text, count = re.subn(r"(?m)^(\s*skin:\s*).*$", r"\1current", text)
    if count == 0:
        raise ValueError(f"Could not find 'skin:' key in {config_path}")
    _write_text(config_path, text, dry_run=dry_run)


def update_sofka_config(config_path: Path, palette: Palette, state: ThemeState, dry_run: bool) -> None:
    text = config_path.read_text(encoding="utf-8")
    updated = _replace_toml_sections(text, render_sofka_sections(palette, state))
    _write_text(config_path, updated, dry_run=dry_run)


def update_htop_config(config_path: Path, palette: Palette, dry_run: bool) -> None:
    # htop only supports preset integer color schemes (0=Default dark, 3=Light Terminal)
    # and renders colors via the terminal's 16 ANSI colors.
    scheme = 3 if palette.variant == "light" else 0
    text = config_path.read_text(encoding="utf-8")
    text, count = re.subn(r"(?m)^color_scheme=\d+[ \t]*$", f"color_scheme={scheme}", text)
    if count == 0:
        text = text.rstrip() + f"\ncolor_scheme={scheme}\n"
    _write_text(config_path, text, dry_run=dry_run)


def _toml_str(value: str) -> str:
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def render_palette_toml(palette: Palette) -> str:
    """Serialize a validated Palette back into canonical palette TOML."""
    if not THEME_NAME_RE.match(palette.name) or ".." in palette.name:
        raise ThemeError(f"Invalid theme name {palette.name!r}")
    if palette.variant not in ("dark", "light"):
        raise ThemeError(f"meta.variant must be 'dark' or 'light', got {palette.variant!r}")
    if len(palette.ansi_normal) != 8 or len(palette.ansi_bright) != 8:
        raise ThemeError("ansi.normal and ansi.bright must each contain 8 colors")

    colors = {k: _validate_hex(palette.colors.get(k), f"{palette.name}.colors.{k}") for k in REQUIRED_COLORS}
    normal = [_validate_hex(c, f"{palette.name}.ansi.normal[{i}]") for i, c in enumerate(palette.ansi_normal)]
    bright = [_validate_hex(c, f"{palette.name}.ansi.bright[{i}]") for i, c in enumerate(palette.ansi_bright)]

    normal_str = ", ".join(f'"{c}"' for c in normal)
    bright_str = ", ".join(f'"{c}"' for c in bright)

    lines = [
        "[meta]",
        f"name = {_toml_str(palette.name)}",
        f"display_name = {_toml_str(palette.display_name or palette.name)}",
        f"variant = {_toml_str(palette.variant)}",
        "",
        "[colors]",
        f'bg = "{colors["bg"]}"',
        f'bg_alt = "{colors["bg_alt"]}"',
        f'bg_highlight = "{colors["bg_highlight"]}"',
        f'bg_crust = "{colors["bg_crust"]}"',
        "",
        f'fg = "{colors["fg"]}"',
        f'fg_emphasis = "{colors["fg_emphasis"]}"',
        f'fg_bright = "{colors["fg_bright"]}"',
        f'fg_muted = "{colors["fg_muted"]}"',
        f'fg_subtle = "{colors["fg_subtle"]}"',
        f'on_accent = "{colors["on_accent"]}"',
        "",
        f'cursor = "{colors["cursor"]}"',
        f'cursor_text = "{colors["cursor_text"]}"',
        f'selection_bg = "{colors["selection_bg"]}"',
        f'selection_fg = "{colors["selection_fg"]}"',
        f'border = "{colors["border"]}"',
        f'border_active = "{colors["border_active"]}"',
        "",
        f'red = "{colors["red"]}"',
        f'orange = "{colors["orange"]}"',
        f'yellow = "{colors["yellow"]}"',
        f'green = "{colors["green"]}"',
        f'cyan = "{colors["cyan"]}"',
        f'blue = "{colors["blue"]}"',
        f'violet = "{colors["violet"]}"',
        f'magenta = "{colors["magenta"]}"',
        "",
        "[ansi]",
        f"normal = [{normal_str}]",
        f"bright = [{bright_str}]",
        "",
        "[tools]",
    ]
    for key in ("nvim_plugin", "nvim_colorscheme", "superfile_syntax", "sofka_skin"):
        lines.append(f"{key} = {_toml_str(palette.tools.get(key, ''))}")
    for key, val in sorted(palette.tools.items()):
        if key not in ("nvim_plugin", "nvim_colorscheme", "superfile_syntax", "sofka_skin"):
            lines.append(f"{key} = {_toml_str(val)}")
    return "\n".join(lines) + "\n"


def save_palette(palette: Palette, dry_run: bool = False) -> Path:
    """Validate and write a Palette to themes/palettes/<name>.toml."""
    content = render_palette_toml(palette)
    path = PALETTES_DIR / f"{palette.name}.toml"
    _write_text(path, content, dry_run=dry_run)
    return path


def _reload_live_tools(config_root: Path, dry_run: bool) -> None:
    if dry_run:
        return
    wezterm_cfg = config_root / "wezterm" / "wezterm.lua"
    if wezterm_cfg.exists():
        os.utime(wezterm_cfg, None)

    tmux_conf = config_root / "tmux" / "tmux.conf"
    if tmux_conf.exists():
        probe = subprocess.run(["tmux", "list-sessions"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if probe.returncode == 0:
            subprocess.run(
                ["tmux", "source-file", str(tmux_conf)],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                check=False,
            )


def apply_theme(state: ThemeState, dry_run: bool = False) -> Palette:
    """Validate and apply the given ThemeState across all 9 components."""
    palette = load_palette(state.theme)
    save_state(state, dry_run=dry_run)

    # 1. Alacritty
    _write_text(CONFIG_ROOT / "alacritty" / "theme.toml", render_alacritty(palette, state), dry_run=dry_run)

    # 2. WezTerm
    _write_text(CONFIG_ROOT / "wezterm" / "theme.lua", render_wezterm(palette, state), dry_run=dry_run)

    # 3. tmux
    _write_text(CONFIG_ROOT / "tmux" / "theme.conf", render_tmux(palette, state), dry_run=dry_run)

    # 4. Neovim
    _write_text(
        CONFIG_ROOT / "nvim" / "lua" / "zahaan" / "theme_current.lua",
        render_nvim(palette, state),
        dry_run=dry_run,
    )

    # 5. Starship
    starship_base = CONFIG_ROOT / "starship" / "base.toml"
    _write_text(
        CONFIG_ROOT / "starship" / "starship.toml",
        render_starship(palette, starship_base),
        dry_run=dry_run,
    )

    # 6. Superfile
    _write_text(
        CONFIG_ROOT / "superfile" / "theme" / "current.toml",
        render_superfile_theme(palette),
        dry_run=dry_run,
    )
    update_superfile_config(CONFIG_ROOT / "superfile" / "config.toml", state, dry_run=dry_run)

    # 7. K9s
    _write_text(
        CONFIG_ROOT / "k9s" / "skins" / "current.yaml",
        render_k9s_skin(palette, state),
        dry_run=dry_run,
    )
    update_k9s_config(CONFIG_ROOT / "k9s" / "config.yaml", dry_run=dry_run)

    # 8. Sofka
    update_sofka_config(CONFIG_ROOT / "sofka" / "config.toml", palette, state, dry_run=dry_run)

    # 9. htop
    update_htop_config(CONFIG_ROOT / "htop" / "htoprc", palette, dry_run=dry_run)

    _reload_live_tools(CONFIG_ROOT, dry_run=dry_run)
    return palette


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="theme", description="Manage unified dotfiles theme.")
    sub = parser.add_subparsers(dest="command")

    sub.add_parser("status", help="Show active theme and settings.")
    sub.add_parser("list", help="List available palettes.")

    p_apply = sub.add_parser("apply", help="Re-apply current.toml across all tools.")
    p_apply.add_argument("--dry-run", action="store_true")

    p_set = sub.add_parser("set", help="Switch active theme and apply across all tools.")
    p_set.add_argument("name", help="Palette name under ~/.config/themes/palettes/")
    p_set.add_argument("--transparent", choices=("on", "off", "toggle"), default=None)
    p_set.add_argument("--opacity", type=float, default=None)
    p_set.add_argument("--dry-run", action="store_true")

    p_trans = sub.add_parser("transparent", help="Set or toggle shared background transparency.")
    p_trans.add_argument("mode", nargs="?", choices=("on", "off", "toggle"), default="toggle")
    p_trans.add_argument("--opacity", type=float, default=None)
    p_trans.add_argument("--dry-run", action="store_true")

    sub.add_parser("tui", aliases=["ui", "studio"], help="Launch the interactive Theme Studio TUI.")

    return parser


def _resolve_transparency(current: bool, flag: str | None) -> bool:
    if flag == "on":
        return True
    if flag == "off":
        return False
    if flag == "toggle":
        return not current
    return current


def _run(argv: list[str] | None = None) -> int:
    raw = list(sys.argv[1:] if argv is None else argv)
    known_cmds = {"status", "list", "apply", "set", "transparent", "tui", "ui", "studio", "-h", "--help"}
    if raw and raw[0] not in known_cmds and not raw[0].startswith("-"):
        raw = ["set", *raw]

    args = build_parser().parse_args(raw)
    if args.command in ("tui", "ui", "studio"):
        import tui

        return tui.run_tui()

    state = load_state()

    if args.command in (None, "status"):
        palette = load_palette(state.theme)
        print(
            f"theme={palette.name} ({palette.display_name}, {palette.variant}) "
            f"transparent={str(state.transparent).lower()} opacity={state.opacity:.2f}"
        )
        return 0

    if args.command == "list":
        for name in list_palettes():
            marker = "*" if name == state.theme else " "
            print(f"{marker} {name}")
        return 0

    if args.command == "apply":
        palette = apply_theme(state, dry_run=args.dry_run)
        print(f"Applied '{palette.name}' (transparent={str(state.transparent).lower()})")
        return 0

    if args.command == "set":
        next_state = ThemeState(
            theme=args.name,
            transparent=_resolve_transparency(state.transparent, args.transparent),
            opacity=state.opacity if args.opacity is None else args.opacity,
        )
        palette = apply_theme(next_state, dry_run=args.dry_run)
        print(f"Switched theme to '{palette.name}' (transparent={str(next_state.transparent).lower()})")
        return 0

    if args.command == "transparent":
        next_state = ThemeState(
            theme=state.theme,
            transparent=_resolve_transparency(state.transparent, args.mode),
            opacity=state.opacity if args.opacity is None else args.opacity,
        )
        palette = apply_theme(next_state, dry_run=args.dry_run)
        print(
            f"Transparency {'ON' if next_state.transparent else 'OFF'} "
            f"(opacity={_effective_opacity(next_state):.2f}, theme={palette.name})"
        )
        return 0

    return 1


def main(argv: list[str] | None = None) -> int:
    try:
        return _run(argv)
    except (ThemeError, ValueError, FileNotFoundError, tomllib.TOMLDecodeError, OSError) as exc:
        print(f"Error: {exc}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        return 130


if __name__ == "__main__":
    sys.modules.setdefault("apply", sys.modules[__name__])
    raise SystemExit(main())
