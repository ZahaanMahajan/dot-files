use crate::apply::apply_theme;
use crate::palette::{
    Palette, ThemePaths, ThemeState, derive_palette_colors, hex_to_rgb, is_valid_hex,
    is_valid_theme_name, list_palettes, load_palette, load_state, nudge_hex, save_palette,
};
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
    KeyModifiers, MouseButton, MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui_core::layout::{Constraint, Direction, Layout, Rect};
use ratatui_core::style::{Color, Modifier, Style};
use ratatui_core::terminal::{Frame, Terminal};
use ratatui_core::text::{Line, Span};
use ratatui_crossterm::CrosstermBackend;
use ratatui_widgets::block::Block;
use ratatui_widgets::borders::{BorderType, Borders};
use ratatui_widgets::clear::Clear;
use ratatui_widgets::list::{List, ListItem, ListState};
use ratatui_widgets::paragraph::Paragraph;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, IsTerminal, Stdout};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

const ANSI_NAMES: &[&str] = &[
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
];

const EDITOR_SECTIONS: &[&str] = &["all", "meta", "surfaces", "accents", "ansi", "tools"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldKind {
    Text,
    Variant,
    Color,
    Ansi(usize),
    Tool,
}

#[derive(Debug, Clone)]
struct EditorField {
    section: &'static str,
    key: String,
    label: String,
    kind: FieldKind,
}

fn all_editor_fields() -> Vec<EditorField> {
    let mut fields = vec![
        EditorField {
            section: "meta",
            key: "display_name".into(),
            label: "Display Name".into(),
            kind: FieldKind::Text,
        },
        EditorField {
            section: "meta",
            key: "variant".into(),
            label: "Variant".into(),
            kind: FieldKind::Variant,
        },
    ];

    let surfaces = [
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
    ];
    for (k, label) in surfaces {
        fields.push(EditorField {
            section: "surfaces",
            key: k.into(),
            label: label.into(),
            kind: FieldKind::Color,
        });
    }

    let accents = [
        ("red", "Red"),
        ("orange", "Orange"),
        ("yellow", "Yellow"),
        ("green", "Green"),
        ("cyan", "Cyan"),
        ("blue", "Blue"),
        ("violet", "Violet"),
        ("magenta", "Magenta"),
    ];
    for (k, label) in accents {
        fields.push(EditorField {
            section: "accents",
            key: k.into(),
            label: label.into(),
            kind: FieldKind::Color,
        });
    }

    for (idx, name) in ANSI_NAMES.iter().enumerate() {
        fields.push(EditorField {
            section: "ansi",
            key: (*name).into(),
            label: format!("[{idx:02}] {name}"),
            kind: FieldKind::Ansi(idx),
        });
    }

    let tools = [
        ("nvim_plugin", "Neovim Plugin"),
        ("nvim_colorscheme", "Neovim Scheme"),
        ("superfile_syntax", "Superfile Syntax"),
        ("sofka_skin", "Sofka Skin"),
    ];
    for (k, label) in tools {
        fields.push(EditorField {
            section: "tools",
            key: k.into(),
            label: label.into(),
            kind: FieldKind::Tool,
        });
    }

    fields
}

fn rgb(hex: &str) -> Color {
    let (r, g, b) = hex_to_rgb(hex);
    Color::Rgb(r, g, b)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum AppMode {
    Browse,
    NewModal,
    Editor,
    ConfirmDelete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Info,
    Ok,
    Err,
}

#[derive(Debug, Clone)]
struct NewThemeForm {
    focus: usize,
    name: String,
    display_name: String,
    display_touched: bool,
    base_idx: usize,
    variant: String,
    error: String,
}

#[derive(Debug, Clone)]
struct EditorState {
    palette: Palette,
    dirty: bool,
    section_idx: usize,
    cursor: usize,
    list_state: ListState,
    editing_field: bool,
    edit_buffer: String,
    edit_error: String,
    confirm_discard: bool,
}

pub struct AppState {
    paths: ThemePaths,
    state: ThemeState,
    initial_state: ThemeState,
    last_blur: u32,
    palettes: BTreeMap<String, Palette>,
    names: Vec<String>,
    cursor: usize,
    list_state: ListState,
    filter_mode: bool,
    filter_text: String,
    live_sync: bool,
    pending_apply_at: Option<Instant>,
    status_msg: String,
    status_kind: StatusKind,
    mode: AppMode,
    new_form: Option<NewThemeForm>,
    editor: Option<EditorState>,
    delete_target: Option<String>,
    all_fields: Vec<EditorField>,
    left_list_area: Rect,
}

impl AppState {
    pub fn load(paths: ThemePaths) -> Result<Self, String> {
        let state = load_state(&paths)?;
        let names = list_palettes(&paths);
        if names.is_empty() {
            return Err(format!("No palettes found under {}", paths.palettes_dir.display()));
        }
        let mut palettes = BTreeMap::new();
        for name in &names {
            palettes.insert(name.clone(), load_palette(&paths, name)?);
        }
        let cursor = names.iter().position(|n| n == &state.theme).unwrap_or(0);
        let mut list_state = ListState::default();
        list_state.select(Some(cursor));

        let last_blur = if state.blur > 0 { state.blur } else { 32 };
        Ok(Self {
            paths,
            initial_state: state.clone(),
            state,
            last_blur,
            palettes,
            status_msg: format!("Loaded {} themes from {}", names.len(), "~/.config/themes/palettes"),
            names,
            cursor,
            list_state,
            filter_mode: false,
            filter_text: String::new(),
            live_sync: true,
            pending_apply_at: None,
            status_kind: StatusKind::Info,
            mode: AppMode::Browse,
            new_form: None,
            editor: None,
            delete_target: None,
            all_fields: all_editor_fields(),
            left_list_area: Rect::default(),
        })
    }

    fn filtered_names(&self) -> Vec<String> {
        if self.filter_text.is_empty() {
            return self.names.clone();
        }
        let q = self.filter_text.to_ascii_lowercase();
        self.names
            .iter()
            .filter(|n| {
                n.to_ascii_lowercase().contains(&q)
                    || self
                        .palettes
                        .get(*n)
                        .is_some_and(|p| p.display_name.to_ascii_lowercase().contains(&q))
            })
            .cloned()
            .collect()
    }

    fn selected_name(&self) -> Option<String> {
        let items = self.filtered_names();
        if items.is_empty() {
            return None;
        }
        let idx = self.cursor.min(items.len() - 1);
        Some(items[idx].clone())
    }

    fn active_palette(&self) -> &Palette {
        self.palettes
            .get(&self.state.theme)
            .or_else(|| self.palettes.values().next())
            .expect("at least one palette exists")
    }

    fn preview_palette(&self) -> &Palette {
        if self.mode == AppMode::Editor
            && let Some(ed) = &self.editor
        {
            return &ed.palette;
        }
        if let Some(sel) = self.selected_name()
            && let Some(p) = self.palettes.get(&sel)
        {
            return p;
        }
        self.active_palette()
    }

    fn visible_editor_fields(&self, ed: &EditorState) -> Vec<EditorField> {
        let sec = EDITOR_SECTIONS[ed.section_idx];
        if sec == "all" {
            return self.all_fields.clone();
        }
        self.all_fields
            .iter()
            .filter(|f| f.section == sec)
            .cloned()
            .collect()
    }

    fn apply_state_now(&mut self, next_state: ThemeState, label: &str) -> bool {
        let t0 = Instant::now();
        match apply_theme(&self.paths, &next_state, false, true) {
            Ok(palette) => {
                let ms = t0.elapsed().as_millis();
                self.state = next_state;
                self.palettes.insert(palette.name.clone(), palette.clone());
                self.status_msg = format!(
                    "{label}: {} ({} {:.2}, blur {}) [{ms}ms]",
                    palette.name,
                    if self.state.transparent { "transparent" } else { "opaque" },
                    self.state.opacity,
                    self.state.effective_blur()
                );
                self.status_kind = StatusKind::Ok;
                true
            }
            Err(err) => {
                self.status_msg = err;
                self.status_kind = StatusKind::Err;
                false
            }
        }
    }

    fn reload_palettes(&mut self, prefer: Option<&str>) {
        let names = list_palettes(&self.paths);
        let mut map = BTreeMap::new();
        for n in &names {
            if let Ok(p) = load_palette(&self.paths, n) {
                map.insert(n.clone(), p);
            }
        }
        self.names = names;
        self.palettes = map;
        let target = prefer.unwrap_or(&self.state.theme);
        if let Some(pos) = self.names.iter().position(|n| n == target) {
            self.cursor = pos;
        } else {
            self.cursor = 0;
        }
        self.list_state.select(Some(self.cursor));
    }
}

fn get_field_value(p: &Palette, fld: &EditorField) -> String {
    match fld.kind {
        FieldKind::Text => p.display_name.clone(),
        FieldKind::Variant => p.variant.clone(),
        FieldKind::Color => p.col(&fld.key).to_string(),
        FieldKind::Ansi(idx) => {
            if idx < 8 {
                p.ansi_normal[idx].clone()
            } else {
                p.ansi_bright[idx - 8].clone()
            }
        }
        FieldKind::Tool => p.tools.get(&fld.key).cloned().unwrap_or_default(),
    }
}

fn set_field_value(p: &mut Palette, fld: &EditorField, value: &str) -> Result<(), String> {
    match fld.kind {
        FieldKind::Text => {
            let trimmed = value.trim();
            p.display_name = if trimmed.is_empty() {
                p.name.clone()
            } else {
                trimmed.to_string()
            };
        }
        FieldKind::Variant => {
            if value != "dark" && value != "light" {
                return Err("Variant must be 'dark' or 'light'".into());
            }
            p.variant = value.to_string();
        }
        FieldKind::Color => {
            let clean = if value.starts_with('#') {
                value.to_string()
            } else {
                format!("#{value}")
            };
            if !is_valid_hex(&clean) {
                return Err(format!("Expected #rrggbb hex, got {value:?}"));
            }
            p.colors.insert(fld.key.clone(), clean.to_ascii_lowercase());
        }
        FieldKind::Ansi(idx) => {
            let clean = if value.starts_with('#') {
                value.to_string()
            } else {
                format!("#{value}")
            };
            if !is_valid_hex(&clean) {
                return Err(format!("Expected #rrggbb hex, got {value:?}"));
            }
            let lower = clean.to_ascii_lowercase();
            if idx < 8 {
                p.ansi_normal[idx] = lower;
            } else {
                p.ansi_bright[idx - 8] = lower;
            }
        }
        FieldKind::Tool => {
            p.tools.insert(fld.key.clone(), value.trim().to_string());
        }
    }
    Ok(())
}

fn build_preview_lines(p: &Palette, area: Rect) -> Vec<Line<'static>> {
    let bg = rgb(p.col("bg"));
    let bg_alt = rgb(p.col("bg_alt"));
    let bg_hl = rgb(p.col("bg_highlight"));
    let fg = rgb(p.col("fg"));
    let fg_emp = rgb(p.col("fg_emphasis"));
    let fg_br = rgb(p.col("fg_bright"));
    let fg_mut = rgb(p.col("fg_muted"));
    let fg_sub = rgb(p.col("fg_subtle"));
    let on_acc = rgb(p.col("on_accent"));
    let blue = rgb(p.col("blue"));
    let cyan = rgb(p.col("cyan"));
    let yellow = rgb(p.col("yellow"));
    let green = rgb(p.col("green"));
    let red = rgb(p.col("red"));
    let orange = rgb(p.col("orange"));
    let violet = rgb(p.col("violet"));
    let magenta = rgb(p.col("magenta"));
    let border = rgb(p.col("border"));
    let border_act = rgb(p.col("border_active"));
    let cursor = rgb(p.col("cursor"));

    let mut lines: Vec<Line<'static>> = Vec::new();
    let badge_bg = if p.variant == "light" { yellow } else { cyan };

    lines.push(Line::from(vec![
        Span::styled("  ", Style::default().bg(bg)),
        Span::styled(
            format!(" {} ", p.display_name),
            Style::default().fg(on_acc).bg(blue).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" ", Style::default().bg(bg)),
        Span::styled(
            format!(" {} ", p.variant.to_ascii_uppercase()),
            Style::default().fg(on_acc).bg(badge_bg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("  {}.toml", p.name), Style::default().fg(fg_mut).bg(bg)),
    ]));
    lines.push(Line::from(Span::styled("", Style::default().bg(bg))));

    let surfaces = [
        ("bg", p.col("bg")),
        ("alt", p.col("bg_alt")),
        ("hl", p.col("bg_highlight")),
        ("crust", p.col("bg_crust")),
        ("fg", p.col("fg")),
        ("mute", p.col("fg_muted")),
    ];
    let mut r1 = vec![Span::styled(
        "  Surfaces   ",
        Style::default().fg(fg_emp).bg(bg).add_modifier(Modifier::BOLD),
    )];
    for (name, hx) in surfaces {
        r1.push(Span::styled("██", Style::default().fg(rgb(hx)).bg(bg)));
        r1.push(Span::styled(format!(" {name} "), Style::default().fg(fg_sub).bg(bg)));
    }
    lines.push(Line::from(r1));

    let accents = [
        ("red", red),
        ("org", orange),
        ("ylw", yellow),
        ("grn", green),
        ("cyn", cyan),
        ("blu", blue),
        ("vlt", violet),
        ("mag", magenta),
    ];
    let mut r2 = vec![Span::styled(
        "  Accents    ",
        Style::default().fg(fg_emp).bg(bg).add_modifier(Modifier::BOLD),
    )];
    for (name, col) in accents {
        r2.push(Span::styled("██", Style::default().fg(col).bg(bg)));
        r2.push(Span::styled(format!("{name} "), Style::default().fg(fg_sub).bg(bg)));
    }
    lines.push(Line::from(r2));

    let mut r_ansi = vec![Span::styled(
        "  ANSI 0-15  ",
        Style::default().fg(fg_emp).bg(bg).add_modifier(Modifier::BOLD),
    )];
    for hx in &p.ansi_normal {
        r_ansi.push(Span::styled("██", Style::default().fg(rgb(hx)).bg(bg)));
    }
    r_ansi.push(Span::styled(" ", Style::default().bg(bg)));
    for hx in &p.ansi_bright {
        r_ansi.push(Span::styled("██", Style::default().fg(rgb(hx)).bg(bg)));
    }
    lines.push(Line::from(r_ansi));
    lines.push(Line::from(Span::styled("", Style::default().bg(bg))));

    let box_w = area.width.saturating_sub(4) as usize;
    let inner_w = box_w.saturating_sub(2);

    if area.height >= 12 && inner_w >= 20 {
        let nvim_scheme = p.tool("nvim_colorscheme", "custom");
        let top_title = format!("─ Neovim ({nvim_scheme}) ");
        let fill_top = inner_w.saturating_sub(top_title.chars().count());
        lines.push(Line::from(vec![
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled("╭", Style::default().fg(border).bg(bg)),
            Span::styled(
                format!("─ Neovim "),
                Style::default().fg(blue).bg(bg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("({nvim_scheme}) "), Style::default().fg(fg_mut).bg(bg)),
            Span::styled("─".repeat(fill_top), Style::default().fg(border).bg(bg)),
            Span::styled("╮", Style::default().fg(border).bg(bg)),
        ]));

        let code1 = vec![
            Span::styled(" 1 ", Style::default().fg(fg_mut).bg(bg)),
            Span::styled("local ", Style::default().fg(violet).bg(bg)),
            Span::styled("theme", Style::default().fg(fg_emp).bg(bg)),
            Span::styled(" = ", Style::default().fg(fg).bg(bg)),
            Span::styled("require", Style::default().fg(blue).bg(bg)),
            Span::styled("(", Style::default().fg(fg).bg(bg)),
            Span::styled("\"zahaan.theme\"", Style::default().fg(green).bg(bg)),
            Span::styled(")", Style::default().fg(fg).bg(bg)),
        ];
        lines.push(box_line(inner_w, code1, border, bg, bg));

        let code2 = vec![
            Span::styled(
                " 2 ",
                Style::default().fg(yellow).bg(bg_alt).add_modifier(Modifier::BOLD),
            ),
            Span::styled("if ", Style::default().fg(magenta).bg(bg_alt)),
            Span::styled("theme.variant", Style::default().fg(cyan).bg(bg_alt)),
            Span::styled(" == ", Style::default().fg(fg).bg(bg_alt)),
            Span::styled(format!("\"{}\"", p.variant), Style::default().fg(green).bg(bg_alt)),
            Span::styled(" then", Style::default().fg(magenta).bg(bg_alt)),
        ];
        lines.push(box_line(inner_w, code2, border, bg_alt, bg));

        let code3 = vec![
            Span::styled(" 3 ", Style::default().fg(fg_mut).bg(bg)),
            Span::styled("  return ", Style::default().fg(magenta).bg(bg)),
            Span::styled("{ ", Style::default().fg(fg).bg(bg)),
            Span::styled("bg", Style::default().fg(cyan).bg(bg)),
            Span::styled(" = ", Style::default().fg(fg).bg(bg)),
            Span::styled(format!("\"{}\"", p.col("bg")), Style::default().fg(orange).bg(bg)),
            Span::styled(", ", Style::default().fg(fg).bg(bg)),
            Span::styled("ok", Style::default().fg(cyan).bg(bg)),
            Span::styled(" = ", Style::default().fg(fg).bg(bg)),
            Span::styled("true", Style::default().fg(orange).bg(bg)),
            Span::styled(" }", Style::default().fg(fg).bg(bg)),
        ];
        lines.push(box_line(inner_w, code3, border, bg, bg));

        let lualine = vec![
            Span::styled(
                "   ",
                Style::default().fg(on_acc).bg(cyan).add_modifier(Modifier::BOLD),
            ),
            Span::styled("", Style::default().fg(cyan).bg(bg_alt)),
            Span::styled(" lua/zahaan/theme.lua ", Style::default().fg(fg_br).bg(bg_alt)),
        ];
        lines.push(box_line(inner_w, lualine, border, bg_alt, bg));

        lines.push(Line::from(vec![
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled(format!("╰{}╯", "─".repeat(inner_w)), Style::default().fg(border).bg(bg)),
        ]));
        lines.push(Line::from(Span::styled("", Style::default().bg(bg))));
    }

    if area.height >= 19 && inner_w >= 20 {
        let title = "─ Starship · tmux · TUIs ";
        let fill = inner_w.saturating_sub(title.chars().count());
        lines.push(Line::from(vec![
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled("╭", Style::default().fg(border_act).bg(bg)),
            Span::styled(
                title,
                Style::default().fg(cyan).bg(bg).add_modifier(Modifier::BOLD),
            ),
            Span::styled("─".repeat(fill), Style::default().fg(border_act).bg(bg)),
            Span::styled("╮", Style::default().fg(border_act).bg(bg)),
        ]));

        let prompt1 = vec![
            Span::styled(
                " ~/.config",
                Style::default().fg(cyan).bg(bg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" on ", Style::default().fg(fg).bg(bg)),
            Span::styled(
                "development",
                Style::default().fg(violet).bg(bg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" [!?]", Style::default().fg(red).bg(bg).add_modifier(Modifier::BOLD)),
            Span::styled(
                " (ap-south-1)",
                Style::default().fg(yellow).bg(bg).add_modifier(Modifier::BOLD),
            ),
        ];
        lines.push(box_line(inner_w, prompt1, border_act, bg, bg));

        let prompt2 = vec![
            Span::styled(" ❯ ", Style::default().fg(green).bg(bg).add_modifier(Modifier::BOLD)),
            Span::styled("theme ", Style::default().fg(fg).bg(bg)),
            Span::styled(p.name.clone(), Style::default().fg(blue).bg(bg)),
            Span::styled("█", Style::default().fg(cursor).bg(bg)),
        ];
        lines.push(box_line(inner_w, prompt2, border_act, bg, bg));

        let mut tmux_left = vec![
            Span::styled(
                " main ",
                Style::default().fg(on_acc).bg(cyan).add_modifier(Modifier::BOLD),
            ),
            Span::styled("", Style::default().fg(cyan).bg(bg_alt)),
        ];
        if inner_w >= 47 {
            tmux_left.extend([
                Span::styled(" zahaan ", Style::default().fg(fg_emp).bg(bg_alt)),
                Span::styled("", Style::default().fg(bg_alt).bg(bg)),
                Span::styled("", Style::default().fg(bg).bg(bg_alt)),
            ]);
        }
        tmux_left.extend([
            Span::styled(
                " 0 ",
                Style::default().fg(yellow).bg(bg_alt).add_modifier(Modifier::BOLD),
            ),
            Span::styled("", Style::default().fg(bg_alt).bg(yellow)),
            Span::styled(
                " .config ",
                Style::default().fg(on_acc).bg(yellow).add_modifier(Modifier::BOLD),
            ),
            Span::styled("", Style::default().fg(yellow).bg(bg)),
        ]);

        let tmux_right = vec![
            Span::styled("", Style::default().fg(bg_alt).bg(bg)),
            Span::styled(" 21:05 ", Style::default().fg(fg_emp).bg(bg_alt)),
            Span::styled("", Style::default().fg(blue).bg(bg_alt)),
            Span::styled(
                " host ",
                Style::default().fg(on_acc).bg(blue).add_modifier(Modifier::BOLD),
            ),
        ];
        let used: usize = tmux_left
            .iter()
            .chain(tmux_right.iter())
            .map(|s| s.content.chars().count())
            .sum();
        let mid_pad = inner_w.saturating_sub(used).max(1);
        let mut tmux_row = tmux_left;
        tmux_row.push(Span::styled(" ".repeat(mid_pad), Style::default().bg(bg)));
        tmux_row.extend(tmux_right);
        lines.push(box_line(inner_w, tmux_row, border_act, bg, bg));

        let tui_row = vec![
            Span::styled(
                " spf ",
                Style::default().fg(on_acc).bg(blue).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" border ", Style::default().fg(border_act).bg(bg)),
            Span::styled("selected", Style::default().fg(cyan).bg(bg_hl)),
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled(
                " k9s ",
                Style::default().fg(on_acc).bg(green).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ok ", Style::default().fg(green).bg(bg)),
            Span::styled("warn ", Style::default().fg(yellow).bg(bg)),
            Span::styled("err", Style::default().fg(red).bg(bg)),
        ];
        lines.push(box_line(inner_w, tui_row, border_act, bg, bg));

        lines.push(Line::from(vec![
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled(
                format!("╰{}╯", "─".repeat(inner_w)),
                Style::default().fg(border_act).bg(bg),
            ),
        ]));
    }

    lines
}

fn box_line(
    inner_w: usize,
    spans: Vec<Span<'static>>,
    border_col: Color,
    row_bg: Color,
    outer_bg: Color,
) -> Line<'static> {
    let mut out = vec![
        Span::styled("  ", Style::default().bg(outer_bg)),
        Span::styled("│", Style::default().fg(border_col).bg(outer_bg)),
    ];
    let mut used = 0usize;
    for sp in spans {
        if used >= inner_w {
            break;
        }
        let avail = inner_w - used;
        let ch_count = sp.content.chars().count();
        if ch_count <= avail {
            used += ch_count;
            out.push(sp);
        } else {
            let truncated: String = sp.content.chars().take(avail).collect();
            used += avail;
            out.push(Span::styled(truncated, sp.style));
        }
    }
    if used < inner_w {
        out.push(Span::styled(" ".repeat(inner_w - used), Style::default().bg(row_bg)));
    }
    out.push(Span::styled("│", Style::default().fg(border_col).bg(outer_bg)));
    Line::from(out)
}

pub fn draw_app(frame: &mut Frame<'_>, app: &mut AppState) {
    let area = frame.area();
    if area.width < 40 || area.height < 12 {
        return;
    }

    let chrome = app.active_palette().clone();
    let bg = rgb(chrome.col("bg"));
    let bg_alt = rgb(chrome.col("bg_alt"));
    let bg_hl = rgb(chrome.col("bg_highlight"));
    let fg = rgb(chrome.col("fg"));
    let fg_emp = rgb(chrome.col("fg_emphasis"));
    let fg_br = rgb(chrome.col("fg_bright"));
    let fg_mut = rgb(chrome.col("fg_muted"));
    let fg_sub = rgb(chrome.col("fg_subtle"));
    let on_acc = rgb(chrome.col("on_accent"));
    let cyan = rgb(chrome.col("cyan"));
    let blue = rgb(chrome.col("blue"));
    let yellow = rgb(chrome.col("yellow"));
    let green = rgb(chrome.col("green"));
    let red = rgb(chrome.col("red"));
    let orange = rgb(chrome.col("orange"));
    let border = rgb(chrome.col("border"));
    let border_act = rgb(chrome.col("border_active"));
    let cursor_col = rgb(chrome.col("cursor"));

    let root_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(8),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(area);

    // Header bar
    let trans_txt = if app.state.transparent {
        format!("transparent {:.2} · blur {}", app.state.opacity, app.state.blur)
    } else {
        format!("opaque · blur {}", app.state.blur)
    };
    let live_txt = if app.live_sync { "LIVE ON" } else { "LIVE OFF" };
    let mut header_spans = vec![
        Span::styled(
            " ◆ Theme Studio ",
            Style::default().fg(on_acc).bg(cyan).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" ", Style::default().bg(bg_alt)),
        Span::styled(
            format!(" {} ", chrome.name),
            Style::default().fg(fg_br).bg(bg_hl).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(" [{}] ", chrome.variant),
            Style::default()
                .fg(if chrome.variant == "light" { yellow } else { fg_mut })
                .bg(bg_alt),
        ),
        Span::styled(format!(" {trans_txt} "), Style::default().fg(blue).bg(bg_alt)),
        Span::styled(
            format!(" {live_txt} "),
            Style::default()
                .fg(on_acc)
                .bg(if app.live_sync { green } else { fg_mut })
                .add_modifier(Modifier::BOLD),
        ),
    ];
    if app.mode == AppMode::Editor
        && let Some(ed) = &app.editor
        && ed.dirty
    {
        header_spans.push(Span::styled(
            " *UNSAVED ",
            Style::default().fg(on_acc).bg(orange).add_modifier(Modifier::BOLD),
        ));
    }
    let header = Paragraph::new(Line::from(header_spans)).style(Style::default().bg(bg_alt).fg(fg));
    frame.render_widget(header, root_chunks[0]);

    // Body split (left pane 41% in browse, up to 50% in editor)
    let raw_left = if app.mode == AppMode::Editor {
        (area.width / 2).clamp(32, 46)
    } else {
        ((area.width as f32 * 0.41) as u16).clamp(32, 46)
    };
    let left_w = raw_left.min(area.width.saturating_sub(24));
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(left_w), Constraint::Min(24)])
        .split(root_chunks[1]);

    // Left pane
    if app.mode == AppMode::Editor
        && let Some(ed) = app.editor.as_mut()
    {
        let fields = app.all_fields.iter().filter(|f| {
            let sec = EDITOR_SECTIONS[ed.section_idx];
            sec == "all" || f.section == sec
        }).cloned().collect::<Vec<_>>();
        if !fields.is_empty() {
            ed.cursor = ed.cursor.min(fields.len() - 1);
            ed.list_state.select(Some(ed.cursor));
        } else {
            ed.cursor = 0;
            ed.list_state.select(None);
        }

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_act).bg(bg))
            .style(Style::default().bg(bg).fg(fg))
            .title(Line::from(vec![
                Span::styled(" Editing ", Style::default().fg(cyan).add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!("{} ", ed.palette.name),
                    Style::default().fg(fg_br).add_modifier(Modifier::BOLD),
                ),
            ]))
            .title_bottom(Line::from(Span::styled(" Tab Section ", Style::default().fg(fg_mut))));

        let inner = block.inner(body_chunks[0]);
        frame.render_widget(block, body_chunks[0]);

        let ed_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(2), Constraint::Min(2), Constraint::Length(2)])
            .split(inner);

        // Tabs
        let mut tab_spans = vec![Span::raw(" ")];
        for (i, sec) in EDITOR_SECTIONS.iter().enumerate() {
            let active = i == ed.section_idx;
            tab_spans.push(Span::styled(
                format!(" {sec} "),
                Style::default()
                    .fg(if active { on_acc } else { fg_mut })
                    .bg(if active { blue } else { bg_alt })
                    .add_modifier(if active { Modifier::BOLD } else { Modifier::empty() }),
            ));
            tab_spans.push(Span::raw(" "));
        }
        let tabs_p = Paragraph::new(vec![
            Line::from(tab_spans),
            Line::from(Span::styled("─".repeat(inner.width as usize), Style::default().fg(border))),
        ])
        .style(Style::default().bg(bg));
        frame.render_widget(tabs_p, ed_chunks[0]);

        app.left_list_area = ed_chunks[1];
        let items: Vec<ListItem<'_>> = fields
            .iter()
            .enumerate()
            .map(|(idx, fld)| {
                let sel = idx == ed.cursor;
                let row_bg = if sel { bg_hl } else { bg };
                let row_fg = if sel { fg_br } else { fg };
                let val = get_field_value(&ed.palette, fld);
                let is_col = matches!(fld.kind, FieldKind::Color | FieldKind::Ansi(_));
                let mut spans = vec![Span::styled(
                    if sel { " ❯ " } else { "   " },
                    Style::default().fg(cyan).bg(row_bg),
                )];
                if is_col && is_valid_hex(&val) {
                    spans.push(Span::styled("██ ", Style::default().fg(rgb(&val)).bg(row_bg)));
                } else {
                    spans.push(Span::styled("·· ", Style::default().fg(fg_mut).bg(row_bg)));
                }
                let label_padded: String = format!("{:<17}", fld.label).chars().take(17).collect();
                spans.push(Span::styled(
                    label_padded,
                    Style::default()
                        .fg(row_fg)
                        .bg(row_bg)
                        .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
                ));
                if sel && ed.editing_field {
                    spans.push(Span::styled(
                        ed.edit_buffer.clone(),
                        Style::default().fg(yellow).bg(bg_alt).add_modifier(Modifier::BOLD),
                    ));
                    spans.push(Span::styled("▌", Style::default().fg(cursor_col).bg(bg_alt)));
                } else {
                    let vfg = if fld.kind == FieldKind::Variant {
                        cyan
                    } else if sel {
                        fg_emp
                    } else {
                        fg_sub
                    };
                    spans.push(Span::styled(
                        if val.is_empty() { "(empty)".into() } else { val },
                        Style::default().fg(vfg).bg(row_bg),
                    ));
                }
                ListItem::new(Line::from(spans)).style(Style::default().bg(row_bg))
            })
            .collect();
        let list = List::new(items).style(Style::default().bg(bg));
        frame.render_stateful_widget(list, ed_chunks[1], &mut ed.list_state);

        let hint_line = if ed.confirm_discard {
            Line::from(Span::styled(
                " Unsaved: [s] Save  [d] Discard  [Esc] Cancel",
                Style::default().fg(yellow).bg(bg_alt).add_modifier(Modifier::BOLD),
            ))
        } else if !ed.edit_error.is_empty() {
            Line::from(Span::styled(
                format!(" ! {}", ed.edit_error),
                Style::default().fg(red).add_modifier(Modifier::BOLD),
            ))
        } else if ed.editing_field {
            Line::from(Span::styled(
                " Type value • Enter Confirm • Esc Cancel",
                Style::default().fg(cyan),
            ))
        } else {
            Line::from(Span::styled(
                " Enter Edit • [/] Shade • a Auto • s Save • O nvim",
                Style::default().fg(fg_mut),
            ))
        };
        let ed_foot = Paragraph::new(vec![
            Line::from(Span::styled("─".repeat(inner.width as usize), Style::default().fg(border))),
            hint_line,
        ])
        .style(Style::default().bg(bg));
        frame.render_widget(ed_foot, ed_chunks[2]);
    } else {
        let items_names = app.filtered_names();
        let cnt = items_names.len();
        if cnt > 0 {
            app.cursor = app.cursor.min(cnt - 1);
            app.list_state.select(Some(app.cursor));
        } else {
            app.cursor = 0;
            app.list_state.select(None);
        }
        let pos = if cnt > 0 { app.cursor + 1 } else { 0 };

        let inner_h = body_chunks[0].height.saturating_sub(2) as usize;
        let scroll_tag = if cnt > inner_h { " ▲▼ " } else { " " };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_act).bg(bg))
            .style(Style::default().bg(bg).fg(fg))
            .title(Line::from(Span::styled(
                format!(" Palettes ({pos}/{cnt}) "),
                Style::default().fg(cyan).add_modifier(Modifier::BOLD),
            )))
            .title_bottom(Line::from(Span::styled(
                format!("{scroll_tag}/ Filter "),
                Style::default().fg(fg_mut),
            )));

        let inner = block.inner(body_chunks[0]);
        frame.render_widget(block, body_chunks[0]);

        let list_area = if app.filter_mode || !app.filter_text.is_empty() {
            let split = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(2), Constraint::Min(1)])
                .split(inner);
            let f_line = Line::from(vec![
                Span::styled(" / ", Style::default().fg(on_acc).bg(yellow).add_modifier(Modifier::BOLD)),
                Span::styled(format!(" {}", app.filter_text), Style::default().fg(fg_br).bg(bg_alt)),
                Span::styled(
                    if app.filter_mode { "▌" } else { "" },
                    Style::default().fg(cursor_col).bg(bg_alt),
                ),
            ]);
            let f_p = Paragraph::new(vec![
                f_line,
                Line::from(Span::styled("─".repeat(inner.width as usize), Style::default().fg(border))),
            ])
            .style(Style::default().bg(bg));
            frame.render_widget(f_p, split[0]);
            split[1]
        } else {
            inner
        };

        app.left_list_area = list_area;
        let inner_w = list_area.width as usize;
        let swatch_w = 5usize;
        let tag_w = 7usize;
        let name_w = inner_w.saturating_sub(5 + tag_w + swatch_w + 2).max(6);

        let list_items: Vec<ListItem<'_>> = if items_names.is_empty() {
            vec![ListItem::new(Line::from(Span::styled(
                "  (no matching themes)",
                Style::default().fg(fg_mut),
            )))]
        } else {
            items_names
                .iter()
                .enumerate()
                .map(|(idx, name)| {
                    let p = &app.palettes[name];
                    let selected = idx == app.cursor;
                    let active = name == &app.state.theme;
                    let row_bg = if selected { bg_hl } else { bg };
                    let row_fg = if selected {
                        fg_br
                    } else if active {
                        fg_emp
                    } else {
                        fg
                    };

                    let raw_chars: Vec<char> = name.chars().collect();
                    let disp_raw = if raw_chars.len() > name_w {
                        let mut s: String = raw_chars.into_iter().take(name_w.saturating_sub(1)).collect();
                        s.push('…');
                        s
                    } else {
                        name.clone()
                    };
                    let disp = format!("{disp_raw:<width$}", width = name_w + 1);
                    let tag = format!("{:<7}", format!("[{}]", p.variant));
                    let tag_fg = if p.variant == "light" { yellow } else { fg_mut };

                    ListItem::new(Line::from(vec![
                        Span::styled(
                            if selected { " ❯ " } else { "   " },
                            Style::default().fg(cyan).bg(row_bg).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            if active { "● " } else { "  " },
                            Style::default().fg(green).bg(row_bg).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            disp,
                            Style::default()
                                .fg(row_fg)
                                .bg(row_bg)
                                .add_modifier(if selected || active {
                                    Modifier::BOLD
                                } else {
                                    Modifier::empty()
                                }),
                        ),
                        Span::styled("█", Style::default().fg(rgb(p.col("bg"))).bg(row_bg)),
                        Span::styled("█", Style::default().fg(rgb(p.col("blue"))).bg(row_bg)),
                        Span::styled("█", Style::default().fg(rgb(p.col("cyan"))).bg(row_bg)),
                        Span::styled("█ ", Style::default().fg(rgb(p.col("yellow"))).bg(row_bg)),
                        Span::styled(tag, Style::default().fg(tag_fg).bg(row_bg)),
                    ]))
                    .style(Style::default().bg(row_bg))
                })
                .collect()
        };
        let list = List::new(list_items).style(Style::default().bg(bg));
        frame.render_stateful_widget(list, list_area, &mut app.list_state);
    }

    // Right preview pane
    let preview_p = app.preview_palette().clone();
    let p_bg = rgb(preview_p.col("bg"));
    let p_fg = rgb(preview_p.col("fg"));
    let p_blue = rgb(preview_p.col("blue"));
    let p_mut = rgb(preview_p.col("fg_muted"));
    let preview_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border).bg(p_bg))
        .style(Style::default().bg(p_bg).fg(p_fg))
        .title(Line::from(Span::styled(
            " Live Preview ",
            Style::default().fg(p_blue).add_modifier(Modifier::BOLD),
        )))
        .title_bottom(Line::from(Span::styled(
            format!(" {} ", preview_p.col("bg")),
            Style::default().fg(p_mut),
        )));
    let preview_inner = preview_block.inner(body_chunks[1]);
    let preview_lines = build_preview_lines(&preview_p, preview_inner);
    let preview_para = Paragraph::new(preview_lines)
        .block(preview_block)
        .style(Style::default().bg(p_bg).fg(p_fg));
    frame.render_widget(preview_para, body_chunks[1]);

    // Status bar
    let st_col = match app.status_kind {
        StatusKind::Ok => green,
        StatusKind::Err => red,
        StatusKind::Info => fg_emp,
    };
    let status_para = Paragraph::new(Line::from(vec![
        Span::styled(
            if app.status_kind == StatusKind::Err { " ! " } else { " ● " },
            Style::default().fg(st_col).add_modifier(Modifier::BOLD),
        ),
        Span::styled(app.status_msg.clone(), Style::default().fg(st_col)),
    ]))
    .style(Style::default().bg(bg));
    frame.render_widget(status_para, root_chunks[2]);

    // Key hints footer
    let keys: &[(&str, &str)] = if app.mode == AppMode::Editor {
        &[
            ("↑↓/jk", "Field"),
            ("Enter", "Edit"),
            ("[/]", "Shade"),
            ("a", "Auto-palette"),
            ("s", "Save+Apply"),
            ("O", "nvim"),
            ("Tab", "Section"),
            ("Esc", "Back"),
        ]
    } else {
        &[
            ("↑↓/jk", "Move"),
            ("Enter", "Apply"),
            ("n", "New"),
            ("e", "Edit"),
            ("O", "nvim"),
            ("d", "Del"),
            ("/", "Filter"),
            ("t", "Transp"),
            ("+/-", "Opacity"),
            ("[/]", "Blur"),
            ("b", "Blur0"),
            ("v", "Live"),
            ("u", "Undo"),
            ("q", "Quit"),
        ]
    };
    let mut foot_spans = vec![Span::styled(" ", Style::default().bg(bg_alt))];
    for (k, desc) in keys {
        foot_spans.push(Span::styled(
            format!(" {k} "),
            Style::default().fg(on_acc).bg(blue).add_modifier(Modifier::BOLD),
        ));
        foot_spans.push(Span::styled(
            format!(" {desc} "),
            Style::default().fg(fg_emp).bg(bg_alt),
        ));
    }
    let foot_para = Paragraph::new(Line::from(foot_spans)).style(Style::default().bg(bg_alt));
    frame.render_widget(foot_para, root_chunks[3]);

    // Modals
    if app.mode == AppMode::NewModal
        && let Some(nf) = &app.new_form
    {
        let mw = area.width.saturating_sub(4).min(64);
        let mh = 9u16.min(area.height.saturating_sub(2));
        let modal_area = Rect {
            x: (area.width.saturating_sub(mw)) / 2,
            y: (area.height.saturating_sub(mh)) / 2,
            width: mw,
            height: mh,
        };
        let base_name = &app.names[nf.base_idx % app.names.len()];
        let lines = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled("  Slug Name    : ", Style::default().fg(fg_emp)),
                Span::styled(
                    nf.name.clone(),
                    Style::default()
                        .fg(fg_br)
                        .bg(if nf.focus == 0 { bg_hl } else { bg_alt })
                        .add_modifier(if nf.focus == 0 { Modifier::BOLD } else { Modifier::empty() }),
                ),
                Span::styled(if nf.focus == 0 { "▌" } else { "" }, Style::default().fg(cursor_col).bg(bg_hl)),
            ]),
            Line::from(vec![
                Span::styled("  Display Name : ", Style::default().fg(fg_emp)),
                Span::styled(
                    nf.display_name.clone(),
                    Style::default()
                        .fg(fg_br)
                        .bg(if nf.focus == 1 { bg_hl } else { bg_alt })
                        .add_modifier(if nf.focus == 1 { Modifier::BOLD } else { Modifier::empty() }),
                ),
                Span::styled(if nf.focus == 1 { "▌" } else { "" }, Style::default().fg(cursor_col).bg(bg_hl)),
            ]),
            Line::from(vec![
                Span::styled("  Clone From   : ", Style::default().fg(fg_emp)),
                Span::styled(
                    format!("◀ {base_name} ▶"),
                    Style::default()
                        .fg(cyan)
                        .bg(if nf.focus == 2 { bg_hl } else { bg_alt })
                        .add_modifier(if nf.focus == 2 { Modifier::BOLD } else { Modifier::empty() }),
                ),
            ]),
            Line::from(vec![
                Span::styled("  Variant      : ", Style::default().fg(fg_emp)),
                Span::styled(
                    format!("◀ {} ▶", nf.variant),
                    Style::default()
                        .fg(yellow)
                        .bg(if nf.focus == 3 { bg_hl } else { bg_alt })
                        .add_modifier(if nf.focus == 3 { Modifier::BOLD } else { Modifier::empty() }),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                if nf.error.is_empty() {
                    "  Tab/↑↓ Field • ←→ Cycle • Enter Open Editor • Esc Cancel".to_string()
                } else {
                    format!("  {}", nf.error)
                },
                Style::default().fg(if nf.error.is_empty() { fg_mut } else { red }),
            )),
        ];
        frame.render_widget(Clear, modal_area);
        let modal = Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(border_act).bg(bg_alt))
                .style(Style::default().bg(bg_alt).fg(fg))
                .title(Span::styled(
                    " Create New Theme ",
                    Style::default().fg(cyan).add_modifier(Modifier::BOLD),
                )),
        );
        frame.render_widget(modal, modal_area);
    } else if app.mode == AppMode::ConfirmDelete
        && let Some(target) = &app.delete_target
    {
        let mw = area.width.saturating_sub(4).min(56);
        let mh = 5u16.min(area.height.saturating_sub(2));
        let modal_area = Rect {
            x: (area.width.saturating_sub(mw)) / 2,
            y: (area.height.saturating_sub(mh)) / 2,
            width: mw,
            height: mh,
        };
        let lines = vec![
            Line::from(Span::styled(
                format!("  Delete '{target}.toml' permanently?"),
                Style::default().fg(fg_br).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                "  Press [y] to confirm or [n/Esc] to cancel.",
                Style::default().fg(fg_mut),
            )),
        ];
        frame.render_widget(Clear, modal_area);
        let modal = Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(red).bg(bg_alt))
                .style(Style::default().bg(bg_alt).fg(fg))
                .title(Span::styled(
                    " Confirm Delete ",
                    Style::default().fg(red).add_modifier(Modifier::BOLD),
                )),
        );
        frame.render_widget(modal, modal_area);
    }
}

fn open_external_editor(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut AppState,
    path: PathBuf,
) -> Option<Palette> {
    let editor_cmd = std::env::var("EDITOR")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "nvim".to_string());

    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), DisableMouseCapture, LeaveAlternateScreen);
    let _ = Command::new(&editor_cmd).arg(&path).status();
    let _ = execute!(io::stdout(), EnterAlternateScreen, EnableMouseCapture);
    let _ = enable_raw_mode();
    let _ = terminal.clear();

    let stem = path.file_stem()?.to_str()?;
    match load_palette(&app.paths, stem) {
        Ok(loaded) => {
            app.reload_palettes(Some(&loaded.name));
            Some(loaded)
        }
        Err(err) => {
            app.status_msg = format!("Invalid palette after edit: {err}");
            app.status_kind = StatusKind::Err;
            None
        }
    }
}

fn handle_new_modal_key(app: &mut AppState, key: KeyEvent) {
    let Some(nf) = app.new_form.as_mut() else {
        return;
    };
    match key.code {
        KeyCode::Esc => {
            app.mode = AppMode::Browse;
            app.new_form = None;
        }
        KeyCode::Tab | KeyCode::Down => nf.focus = (nf.focus + 1) % 4,
        KeyCode::BackTab | KeyCode::Up => nf.focus = (nf.focus + 3) % 4,
        KeyCode::Left | KeyCode::Right if nf.focus == 2 => {
            let n = app.names.len();
            nf.base_idx = if key.code == KeyCode::Left {
                (nf.base_idx + n - 1) % n
            } else {
                (nf.base_idx + 1) % n
            };
        }
        KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if nf.focus == 3 => {
            nf.variant = if nf.variant == "dark" {
                "light".into()
            } else {
                "dark".into()
            };
        }
        KeyCode::Enter => {
            let slug = nf.name.trim().to_ascii_lowercase().replace(' ', "-");
            if !is_valid_theme_name(&slug) {
                nf.error = "Enter a valid slug (letters, digits, '-', '_')".into();
                nf.focus = 0;
                return;
            }
            if app.palettes.contains_key(&slug) {
                nf.error = format!("'{slug}' already exists (press Esc and 'e' to edit)");
                nf.focus = 0;
                return;
            }
            let base = &app.palettes[&app.names[nf.base_idx % app.names.len()]];
            let display_name = if nf.display_name.trim().is_empty() {
                title_case(&slug)
            } else {
                nf.display_name.trim().to_string()
            };
            let draft = Palette {
                name: slug.clone(),
                display_name,
                variant: nf.variant.clone(),
                colors: base.colors.clone(),
                ansi_normal: base.ansi_normal.clone(),
                ansi_bright: base.ansi_bright.clone(),
                tools: base.tools.clone(),
            };
            app.editor = Some(EditorState {
                palette: draft,
                dirty: true,
                section_idx: 0,
                cursor: 0,
                list_state: ListState::default(),
                editing_field: false,
                edit_buffer: String::new(),
                edit_error: String::new(),
                confirm_discard: false,
            });
            app.new_form = None;
            app.mode = AppMode::Editor;
            app.status_msg = format!("Editing draft '{slug}' — press 's' to save & apply");
            app.status_kind = StatusKind::Info;
        }
        KeyCode::Backspace => {
            nf.error.clear();
            if nf.focus == 0 {
                nf.name.pop();
                if !nf.display_touched {
                    nf.display_name = title_case(&nf.name);
                }
            } else if nf.focus == 1 {
                nf.display_name.pop();
                nf.display_touched = true;
            }
        }
        KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            nf.error.clear();
            if nf.focus == 0 {
                let mapped = if ch == ' ' { '-' } else { ch };
                if mapped.is_ascii_alphanumeric() || matches!(mapped, '.' | '_' | '-') {
                    nf.name.push(mapped.to_ascii_lowercase());
                    if !nf.display_touched {
                        nf.display_name = title_case(&nf.name);
                    }
                }
            } else if nf.focus == 1 {
                nf.display_name.push(ch);
                nf.display_touched = true;
            }
        }
        _ => {}
    }
}

fn title_case(slug: &str) -> String {
    slug.split('-')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn save_editor(app: &mut AppState) {
    let Some(ed) = app.editor.as_mut() else {
        return;
    };
    if let Err(err) = save_palette(&app.paths, &ed.palette, false) {
        app.status_msg = err;
        app.status_kind = StatusKind::Err;
        return;
    }
    let saved_name = ed.palette.name.clone();
    ed.dirty = false;
    app.reload_palettes(Some(&saved_name));
    let next_state = ThemeState {
        theme: saved_name,
        transparent: app.state.transparent,
        opacity: app.state.opacity,
        blur: app.state.blur,
    };
    app.apply_state_now(next_state, "Saved & applied");
}

fn handle_editor_key(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut AppState,
    key: KeyEvent,
) {
    let fields = {
        let Some(ed) = app.editor.as_ref() else {
            return;
        };
        app.visible_editor_fields(ed)
    };
    let cur_field = {
        let ed = app.editor.as_ref().expect("editor exists");
        fields.get(ed.cursor).cloned()
    };

    if app.editor.as_ref().is_some_and(|e| e.confirm_discard) {
        match key.code {
            KeyCode::Char('s' | 'S') => {
                if let Some(ed) = app.editor.as_mut() {
                    ed.confirm_discard = false;
                }
                save_editor(app);
                app.mode = AppMode::Browse;
                app.editor = None;
            }
            KeyCode::Char('d' | 'D' | 'y' | 'Y') => {
                app.mode = AppMode::Browse;
                app.editor = None;
                app.status_msg = "Discarded unsaved draft edits".into();
                app.status_kind = StatusKind::Info;
            }
            KeyCode::Esc | KeyCode::Char('c' | 'C' | 'n' | 'N') => {
                if let Some(ed) = app.editor.as_mut() {
                    ed.confirm_discard = false;
                }
            }
            _ => {}
        }
        return;
    }

    if app.editor.as_ref().is_some_and(|e| e.editing_field) {
        let ed = app.editor.as_mut().expect("editor exists");
        let Some(fld) = cur_field else {
            ed.editing_field = false;
            return;
        };
        match key.code {
            KeyCode::Esc => {
                ed.editing_field = false;
                ed.edit_buffer.clear();
                ed.edit_error.clear();
            }
            KeyCode::Enter => {
                let buf = ed.edit_buffer.clone();
                match set_field_value(&mut ed.palette, &fld, &buf) {
                    Ok(()) => {
                        ed.dirty = true;
                        ed.editing_field = false;
                        ed.edit_buffer.clear();
                        ed.edit_error.clear();
                        app.status_msg = format!("Updated {}", fld.label);
                        app.status_kind = StatusKind::Info;
                    }
                    Err(err) => ed.edit_error = err,
                }
            }
            KeyCode::Backspace => {
                ed.edit_buffer.pop();
                ed.edit_error.clear();
            }
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                ed.edit_buffer.push(ch);
                ed.edit_error.clear();
            }
            _ => {}
        }
        return;
    }

    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            if app.editor.as_ref().is_some_and(|e| e.dirty) {
                if let Some(ed) = app.editor.as_mut() {
                    ed.confirm_discard = true;
                }
            } else {
                app.mode = AppMode::Browse;
                app.editor = None;
            }
        }
        KeyCode::Tab => {
            if let Some(ed) = app.editor.as_mut() {
                ed.section_idx = (ed.section_idx + 1) % EDITOR_SECTIONS.len();
                ed.cursor = 0;
            }
        }
        KeyCode::BackTab => {
            if let Some(ed) = app.editor.as_mut() {
                ed.section_idx = (ed.section_idx + EDITOR_SECTIONS.len() - 1) % EDITOR_SECTIONS.len();
                ed.cursor = 0;
            }
        }
        KeyCode::Down | KeyCode::Char('j') if !fields.is_empty() => {
            if let Some(ed) = app.editor.as_mut() {
                ed.cursor = (ed.cursor + 1) % fields.len();
            }
        }
        KeyCode::Up | KeyCode::Char('k') if !fields.is_empty() => {
            if let Some(ed) = app.editor.as_mut() {
                ed.cursor = (ed.cursor + fields.len() - 1) % fields.len();
            }
        }
        KeyCode::PageDown if !fields.is_empty() => {
            if let Some(ed) = app.editor.as_mut() {
                ed.cursor = (ed.cursor + 8).min(fields.len() - 1);
            }
        }
        KeyCode::PageUp if !fields.is_empty() => {
            if let Some(ed) = app.editor.as_mut() {
                ed.cursor = ed.cursor.saturating_sub(8);
            }
        }
        KeyCode::Home | KeyCode::Char('g') => {
            if let Some(ed) = app.editor.as_mut() {
                ed.cursor = 0;
            }
        }
        KeyCode::End | KeyCode::Char('G') if !fields.is_empty() => {
            if let Some(ed) = app.editor.as_mut() {
                ed.cursor = fields.len() - 1;
            }
        }
        KeyCode::Enter | KeyCode::Char(' ') => {
            if let (Some(ed), Some(fld)) = (app.editor.as_mut(), cur_field) {
                if fld.kind == FieldKind::Variant {
                    ed.palette.variant = if ed.palette.variant == "dark" {
                        "light".into()
                    } else {
                        "dark".into()
                    };
                    ed.dirty = true;
                    app.status_msg = format!("Variant set to {}", ed.palette.variant);
                    app.status_kind = StatusKind::Info;
                } else {
                    ed.edit_buffer = get_field_value(&ed.palette, &fld);
                    ed.editing_field = true;
                    ed.edit_error.clear();
                }
            }
        }
        KeyCode::Char(ch @ ('[' | ']')) => {
            if let (Some(ed), Some(fld)) = (app.editor.as_mut(), cur_field)
                && matches!(fld.kind, FieldKind::Color | FieldKind::Ansi(_))
            {
                let cur_val = get_field_value(&ed.palette, &fld);
                let new_val = nudge_hex(&cur_val, if ch == '[' { -0.06 } else { 0.06 });
                let _ = set_field_value(&mut ed.palette, &fld, &new_val);
                ed.dirty = true;
                app.status_msg = format!("{}: {cur_val} -> {new_val}", fld.label);
                app.status_kind = StatusKind::Info;
            }
        }
        KeyCode::Char('a') => {
            if let Some(ed) = app.editor.as_mut() {
                ed.palette = derive_palette_colors(&ed.palette);
                ed.dirty = true;
                app.status_msg = "Auto-derived surfaces, borders, and ANSI 0-15 from bg/fg/accents".into();
                app.status_kind = StatusKind::Ok;
            }
        }
        KeyCode::Char('s') => save_editor(app),
        KeyCode::Char('O') => {
            let path = {
                let Some(ed) = app.editor.as_mut() else {
                    return;
                };
                match save_palette(&app.paths, &ed.palette, false) {
                    Ok(p) => {
                        ed.dirty = false;
                        p
                    }
                    Err(err) => {
                        app.status_msg = err;
                        app.status_kind = StatusKind::Err;
                        return;
                    }
                }
            };
            if let Some(loaded) = open_external_editor(terminal, app, path) {
                if let Some(ed) = app.editor.as_mut() {
                    ed.palette = loaded.clone();
                }
                let next_state = ThemeState {
                    theme: loaded.name,
                    transparent: app.state.transparent,
                    opacity: app.state.opacity,
                    blur: app.state.blur,
                };
                app.apply_state_now(next_state, "Saved & applied");
            }
        }
        _ => {}
    }
}

fn handle_delete_key(app: &mut AppState, key: KeyEvent) {
    match key.code {
        KeyCode::Char('y' | 'Y') => {
            if let Some(target) = app.delete_target.take() {
                let path = app.paths.palettes_dir.join(format!("{target}.toml"));
                let _ = fs::remove_file(path);
                app.mode = AppMode::Browse;
                let was_active = app.state.theme == target;
                app.reload_palettes(None);
                if was_active && let Some(fallback) = app.names.first().cloned() {
                    let next_state = ThemeState {
                        theme: fallback,
                        transparent: app.state.transparent,
                        opacity: app.state.opacity,
                        blur: app.state.blur,
                    };
                    app.apply_state_now(next_state, "Deleted & switched");
                } else {
                    app.status_msg = format!("Deleted '{target}'");
                    app.status_kind = StatusKind::Info;
                }
            }
        }
        KeyCode::Char('n' | 'N') | KeyCode::Esc => {
            app.mode = AppMode::Browse;
            app.delete_target = None;
        }
        _ => {}
    }
}

fn schedule_live_apply(app: &mut AppState) {
    if app.live_sync {
        app.pending_apply_at = Some(Instant::now() + Duration::from_millis(100));
    }
}

fn handle_browse_key(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut AppState,
    key: KeyEvent,
) -> bool {
    if app.filter_mode {
        match key.code {
            KeyCode::Esc => {
                app.filter_mode = false;
                app.filter_text.clear();
                app.cursor = 0;
            }
            KeyCode::Enter => app.filter_mode = false,
            KeyCode::Backspace => {
                app.filter_text.pop();
                app.cursor = 0;
            }
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.filter_text.push(ch);
                app.cursor = 0;
            }
            _ => {}
        }
        return true;
    }

    let items = app.filtered_names();
    match key.code {
        KeyCode::Char('q') => return false,
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return false,
        KeyCode::Esc if !app.filter_text.is_empty() => {
            app.filter_text.clear();
            app.cursor = 0;
        }
        KeyCode::Char('/') => app.filter_mode = true,
        KeyCode::Down | KeyCode::Char('j') if !items.is_empty() => {
            app.cursor = (app.cursor + 1) % items.len();
            schedule_live_apply(app);
        }
        KeyCode::Up | KeyCode::Char('k') if !items.is_empty() => {
            app.cursor = (app.cursor + items.len() - 1) % items.len();
            schedule_live_apply(app);
        }
        KeyCode::PageDown if !items.is_empty() => {
            app.cursor = (app.cursor + 8).min(items.len() - 1);
            schedule_live_apply(app);
        }
        KeyCode::PageUp if !items.is_empty() => {
            app.cursor = app.cursor.saturating_sub(8);
            schedule_live_apply(app);
        }
        KeyCode::Home | KeyCode::Char('g') if !items.is_empty() => {
            app.cursor = 0;
            schedule_live_apply(app);
        }
        KeyCode::End | KeyCode::Char('G') if !items.is_empty() => {
            app.cursor = items.len() - 1;
            schedule_live_apply(app);
        }
        KeyCode::Enter if !items.is_empty() => {
            app.pending_apply_at = None;
            if let Some(sel) = app.selected_name() {
                let next_state = ThemeState {
                    theme: sel,
                    transparent: app.state.transparent,
                    opacity: app.state.opacity,
                    blur: app.state.blur,
                };
                app.apply_state_now(next_state, "Applied");
            }
        }
        KeyCode::Char('v') => {
            app.live_sync = !app.live_sync;
            app.pending_apply_at = None;
            app.status_msg = format!("Live terminal sync {}", if app.live_sync { "ON" } else { "OFF" });
            app.status_kind = StatusKind::Info;
        }
        KeyCode::Char('t') => {
            app.pending_apply_at = None;
            let next_state = ThemeState {
                theme: app.state.theme.clone(),
                transparent: !app.state.transparent,
                opacity: app.state.opacity,
                blur: app.state.blur,
            };
            app.apply_state_now(next_state, "Transparency toggled");
        }
        KeyCode::Char(ch @ ('+' | '=' | '-')) => {
            app.pending_apply_at = None;
            let delta = if ch == '-' { -0.05 } else { 0.05 };
            let next_op = ((app.state.opacity + delta).clamp(0.10, 1.00) * 100.0).round() / 100.0;
            let next_state = ThemeState {
                theme: app.state.theme.clone(),
                transparent: if next_op < 1.0 { true } else { app.state.transparent },
                opacity: next_op,
                blur: app.state.blur,
            };
            app.apply_state_now(next_state, "Opacity updated");
        }
        KeyCode::Char(ch @ ('[' | ']')) => {
            app.pending_apply_at = None;
            let next_blur = if ch == '[' {
                app.state.blur.saturating_sub(4)
            } else {
                (app.state.blur + 4).min(128)
            };
            if next_blur > 0 {
                app.last_blur = next_blur;
            }
            let next_state = ThemeState {
                theme: app.state.theme.clone(),
                transparent: if next_blur > 0 { true } else { app.state.transparent },
                opacity: app.state.opacity,
                blur: next_blur,
            };
            app.apply_state_now(next_state, "Kitty blur updated");
        }
        KeyCode::Char('b') => {
            app.pending_apply_at = None;
            let next_blur = if app.state.blur > 0 {
                app.last_blur = app.state.blur;
                0
            } else {
                app.last_blur.max(32)
            };
            let next_state = ThemeState {
                theme: app.state.theme.clone(),
                transparent: if next_blur > 0 { true } else { app.state.transparent },
                opacity: app.state.opacity,
                blur: next_blur,
            };
            app.apply_state_now(next_state, "Kitty blur toggled");
        }
        KeyCode::Char('u') => {
            app.pending_apply_at = None;
            let orig = app.initial_state.clone();
            if app.apply_state_now(orig.clone(), "Reverted") {
                app.reload_palettes(Some(&orig.theme));
            }
        }
        KeyCode::Char('n') => {
            app.pending_apply_at = None;
            let sel = app.selected_name().unwrap_or_else(|| app.state.theme.clone());
            let base_idx = app.names.iter().position(|n| n == &sel).unwrap_or(0);
            let variant = app.palettes[&sel].variant.clone();
            app.new_form = Some(NewThemeForm {
                focus: 0,
                name: String::new(),
                display_name: String::new(),
                display_touched: false,
                base_idx,
                variant,
                error: String::new(),
            });
            app.mode = AppMode::NewModal;
        }
        KeyCode::Char('e') if !items.is_empty() => {
            app.pending_apply_at = None;
            if let Some(sel) = app.selected_name() {
                let p = app.palettes[&sel].clone();
                app.editor = Some(EditorState {
                    palette: p,
                    dirty: false,
                    section_idx: 0,
                    cursor: 0,
                    list_state: ListState::default(),
                    editing_field: false,
                    edit_buffer: String::new(),
                    edit_error: String::new(),
                    confirm_discard: false,
                });
                app.mode = AppMode::Editor;
                app.status_msg = format!("Editing '{sel}' — Enter to edit field, s to save & apply");
                app.status_kind = StatusKind::Info;
            }
        }
        KeyCode::Char('O') if !items.is_empty() => {
            app.pending_apply_at = None;
            if let Some(sel) = app.selected_name() {
                let path = app.paths.palettes_dir.join(format!("{sel}.toml"));
                if let Some(loaded) = open_external_editor(terminal, app, path) {
                    let next_state = ThemeState {
                        theme: loaded.name,
                        transparent: app.state.transparent,
                        opacity: app.state.opacity,
                        blur: app.state.blur,
                    };
                    app.apply_state_now(next_state, "Updated");
                }
            }
        }
        KeyCode::Char('d') if !items.is_empty() => {
            app.pending_apply_at = None;
            if app.names.len() <= 1 {
                app.status_msg = "Cannot delete the last remaining theme.".into();
                app.status_kind = StatusKind::Err;
            } else if let Some(sel) = app.selected_name() {
                app.delete_target = Some(sel);
                app.mode = AppMode::ConfirmDelete;
            }
        }
        _ => {}
    }
    true
}

fn handle_mouse(app: &mut AppState, kind: MouseEventKind, col: u16, row: u16) {
    let area = app.left_list_area;
    let inside = col >= area.x && col < area.x + area.width && row >= area.y && row < area.y + area.height;
    if !inside {
        return;
    }

    match app.mode {
        AppMode::Browse => {
            let items = app.filtered_names();
            if items.is_empty() {
                return;
            }
            match kind {
                MouseEventKind::ScrollDown => {
                    app.cursor = (app.cursor + 1).min(items.len() - 1);
                    schedule_live_apply(app);
                }
                MouseEventKind::ScrollUp => {
                    app.cursor = app.cursor.saturating_sub(1);
                    schedule_live_apply(app);
                }
                MouseEventKind::Down(MouseButton::Left) => {
                    let offset = app.list_state.offset();
                    let clicked = offset + (row - area.y) as usize;
                    if clicked < items.len() {
                        app.cursor = clicked;
                        schedule_live_apply(app);
                    }
                }
                _ => {}
            }
        }
        AppMode::Editor => {
            let fields = {
                let Some(ed) = app.editor.as_ref() else {
                    return;
                };
                app.visible_editor_fields(ed)
            };
            if fields.is_empty() {
                return;
            }
            let Some(ed) = app.editor.as_mut() else {
                return;
            };
            match kind {
                MouseEventKind::ScrollDown => ed.cursor = (ed.cursor + 1).min(fields.len() - 1),
                MouseEventKind::ScrollUp => ed.cursor = ed.cursor.saturating_sub(1),
                MouseEventKind::Down(MouseButton::Left) => {
                    let clicked = ed.list_state.offset() + (row - area.y) as usize;
                    if clicked < fields.len() {
                        ed.cursor = clicked;
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> Result<Terminal<CrosstermBackend<Stdout>>, String> {
        enable_raw_mode().map_err(|e| format!("Failed enabling raw mode: {e}"))?;
        let mut stdout = io::stdout();
        if let Err(e) = execute!(stdout, EnterAlternateScreen, EnableMouseCapture) {
            let _ = disable_raw_mode();
            return Err(format!("Failed entering alternate screen: {e}"));
        }
        let backend = CrosstermBackend::new(stdout);
        Terminal::new(backend).map_err(|e| {
            let _ = disable_raw_mode();
            let _ = execute!(io::stdout(), DisableMouseCapture, LeaveAlternateScreen);
            format!("Failed initializing terminal: {e}")
        })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), DisableMouseCapture, LeaveAlternateScreen);
    }
}

pub fn run_tui(paths: ThemePaths) -> Result<i32, String> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("Theme Studio TUI requires an interactive terminal (TTY).".into());
    }

    let mut app = AppState::load(paths)?;
    let _guard = TerminalGuard;
    let mut terminal = TerminalGuard::enter()?;

    loop {
        if let Some(deadline) = app.pending_apply_at
            && Instant::now() >= deadline
        {
            app.pending_apply_at = None;
            if let Some(sel) = app.selected_name()
                && sel != app.state.theme
            {
                let next_state = ThemeState {
                    theme: sel,
                    transparent: app.state.transparent,
                    opacity: app.state.opacity,
                    blur: app.state.blur,
                };
                app.apply_state_now(next_state, "Live");
            }
        }

        terminal
            .draw(|f| draw_app(f, &mut app))
            .map_err(|e| format!("Draw error: {e}"))?;

        let timeout = if app.pending_apply_at.is_some() {
            Duration::from_millis(35)
        } else {
            Duration::from_millis(250)
        };

        if !event::poll(timeout).map_err(|e| format!("Event poll error: {e}"))? {
            continue;
        }

        match event::read().map_err(|e| format!("Event read error: {e}"))? {
            Event::Key(key) if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) => {
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    break;
                }
                match app.mode {
                    AppMode::NewModal => handle_new_modal_key(&mut app, key),
                    AppMode::Editor => handle_editor_key(&mut terminal, &mut app, key),
                    AppMode::ConfirmDelete => handle_delete_key(&mut app, key),
                    AppMode::Browse => {
                        if !handle_browse_key(&mut terminal, &mut app, key) {
                            break;
                        }
                    }
                }
            }
            Event::Mouse(m) => handle_mouse(&mut app, m.kind, m.column, m.row),
            _ => {}
        }
    }

    Ok(0)
}
