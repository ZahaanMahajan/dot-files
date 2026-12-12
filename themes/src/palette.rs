use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use strsim::jaro_winkler;

pub const REQUIRED_COLOR_KEYS: &[&str] = &[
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
];

#[derive(Debug, Clone)]
pub struct ThemePaths {
    pub config_root: PathBuf,
    pub palettes_dir: PathBuf,
    pub current_file: PathBuf,
}

impl ThemePaths {
    pub fn discover() -> Result<Self, String> {
        let themes_dir = if let Ok(dir) = std::env::var("THEMES_DIR") {
            PathBuf::from(dir)
        } else if let Ok(exe) = std::env::current_exe() {
            let mut found = None;
            let mut cur = exe.parent();
            while let Some(dir) = cur {
                if dir.join("palettes").is_dir() && dir.join("Cargo.toml").is_file() {
                    found = Some(dir.to_path_buf());
                    break;
                }
                cur = dir.parent();
            }
            match found {
                Some(d) => d,
                None => default_themes_dir()?,
            }
        } else {
            default_themes_dir()?
        };

        let config_root = themes_dir
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| format!("Cannot resolve parent config dir for {}", themes_dir.display()))?;

        Ok(Self {
            palettes_dir: themes_dir.join("palettes"),
            current_file: themes_dir.join("current.toml"),
            config_root,
        })
    }
}

fn default_themes_dir() -> Result<PathBuf, String> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Ok(PathBuf::from(xdg).join("themes"));
    }
    let home = std::env::var("HOME").map_err(|_| "HOME environment variable is not set".to_string())?;
    Ok(PathBuf::from(home).join(".config").join("themes"))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeState {
    pub theme: String,
    pub transparent: bool,
    pub opacity: f64,
    pub blur: u32,
}

impl Default for ThemeState {
    fn default() -> Self {
        Self {
            theme: "solarized-osaka".to_string(),
            transparent: false,
            opacity: 0.95,
            blur: 32,
        }
    }
}

impl ThemeState {
    pub fn validated(self) -> Result<Self, String> {
        if !self.opacity.is_finite() || !(0.1..=1.0).contains(&self.opacity) {
            return Err(format!("Opacity must be between 0.1 and 1.0, got {}", self.opacity));
        }
        if self.blur > 128 {
            return Err(format!("Blur must be between 0 and 128, got {}", self.blur));
        }
        Ok(self)
    }

    pub fn effective_opacity(&self) -> f64 {
        if self.transparent { self.opacity } else { 1.0 }
    }

    pub fn effective_blur(&self) -> u32 {
        if self.transparent { self.blur } else { 0 }
    }
}

#[derive(Debug, Clone)]
pub struct Palette {
    pub name: String,
    pub display_name: String,
    pub variant: String,
    pub colors: BTreeMap<String, String>,
    pub ansi_normal: Vec<String>,
    pub ansi_bright: Vec<String>,
    pub tools: BTreeMap<String, String>,
}

impl Palette {
    pub fn col(&self, key: &str) -> &str {
        self.colors.get(key).map(String::as_str).unwrap_or("#000000")
    }

    pub fn tool<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.tools
            .get(key)
            .map(String::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(default)
    }
}

#[derive(Debug, Deserialize)]
struct RawState {
    theme: Option<toml::Value>,
    transparent: Option<toml::Value>,
    opacity: Option<toml::Value>,
    blur: Option<toml::Value>,
}

#[derive(Debug, Deserialize)]
struct RawPalette {
    meta: Option<toml::Value>,
    colors: Option<toml::Value>,
    ansi: Option<toml::Value>,
    tools: Option<toml::Value>,
}

pub fn is_valid_hex(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

pub fn validate_hex(value: &str, label: &str) -> Result<String, String> {
    if !is_valid_hex(value) {
        return Err(format!("Invalid hex color for {label}: {value:?}"));
    }
    Ok(value.to_ascii_lowercase())
}

pub fn is_valid_theme_name(name: &str) -> bool {
    if name.is_empty() || name.contains("..") {
        return false;
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

pub fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    if !is_valid_hex(hex) {
        return (0, 0, 0);
    }
    let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0);
    (r, g, b)
}

pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn blend_hex(h1: &str, h2: &str, t: f64) -> String {
    let (r1, g1, b1) = hex_to_rgb(h1);
    let (r2, g2, b2) = hex_to_rgb(h2);
    let lerp = |a: u8, b: u8| -> u8 {
        ((a as f64) + ((b as f64) - (a as f64)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    rgb_to_hex(lerp(r1, r2), lerp(g1, g2), lerp(b1, b2))
}

pub fn nudge_hex(hex: &str, delta: f64) -> String {
    let target = if delta > 0.0 { "#ffffff" } else { "#000000" };
    blend_hex(hex, target, delta.abs())
}

pub fn list_palettes(paths: &ThemePaths) -> Vec<String> {
    let Ok(entries) = fs::read_dir(&paths.palettes_dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("toml") {
                path.file_stem().and_then(|s| s.to_str()).map(ToString::to_string)
            } else {
                None
            }
        })
        .collect();
    names.sort();
    names
}

pub fn suggest_palette(name: &str, palettes: &[String]) -> Option<String> {
    if palettes.is_empty() {
        return None;
    }
    let norm = |s: &str| -> String {
        s.chars()
            .filter(|c| *c != '-' && *c != '_')
            .map(|c| c.to_ascii_lowercase())
            .collect()
    };
    let norm_input = norm(name);
    for p in palettes {
        if norm(p) == norm_input {
            return Some(p.clone());
        }
    }
    let lower_input = name.to_ascii_lowercase();
    let mut best: Option<(f64, String)> = None;
    for p in palettes {
        let score = jaro_winkler(&lower_input, &p.to_ascii_lowercase())
            .max(jaro_winkler(&norm_input, &norm(p)));
        if score >= 0.72 && best.as_ref().is_none_or(|(b, _)| score > *b) {
            best = Some((score, p.clone()));
        }
    }
    best.map(|(_, s)| s)
}

pub fn load_state(paths: &ThemePaths) -> Result<ThemeState, String> {
    if !paths.current_file.is_file() {
        return Ok(ThemeState::default());
    }
    let content = fs::read_to_string(&paths.current_file)
        .map_err(|e| format!("Failed reading {}: {e}", paths.current_file.display()))?;
    let raw: RawState = toml::from_str(&content)
        .map_err(|e| format!("Malformed TOML in {}: {e}", paths.current_file.display()))?;

    let theme = match raw.theme {
        None => "solarized-osaka".to_string(),
        Some(toml::Value::String(s)) => s,
        Some(_) => return Err(format!("{}: 'theme' must be a string", paths.current_file.display())),
    };
    let transparent = match raw.transparent {
        None => false,
        Some(toml::Value::Boolean(b)) => b,
        Some(_) => {
            return Err(format!(
                "{}: 'transparent' must be a boolean",
                paths.current_file.display()
            ));
        }
    };
    let opacity = match raw.opacity {
        None => 0.95,
        Some(toml::Value::Float(f)) => f,
        Some(toml::Value::Integer(i)) => i as f64,
        Some(_) => {
            return Err(format!(
                "{}: 'opacity' must be a number between 0.1 and 1.0",
                paths.current_file.display()
            ));
        }
    };
    let blur = match raw.blur {
        None => 32,
        Some(toml::Value::Integer(i)) if i >= 0 => u32::try_from(i).map_err(|_| {
            format!(
                "{}: 'blur' must be an integer between 0 and 128",
                paths.current_file.display()
            )
        })?,
        Some(_) => {
            return Err(format!(
                "{}: 'blur' must be an integer between 0 and 128",
                paths.current_file.display()
            ));
        }
    };

    ThemeState {
        theme,
        transparent,
        opacity,
        blur,
    }
    .validated()
}

pub fn save_state(paths: &ThemePaths, state: &ThemeState, dry_run: bool) -> Result<(), String> {
    let content = format!(
        "theme = \"{}\"\ntransparent = {}\nopacity = {:.2}\nblur = {}\n",
        state.theme,
        if state.transparent { "true" } else { "false" },
        state.opacity,
        state.blur
    );
    write_text(&paths.current_file, &content, dry_run)
}

pub fn load_palette(paths: &ThemePaths, name: &str) -> Result<Palette, String> {
    let clean = name.strip_suffix(".toml").unwrap_or(name);
    if !is_valid_theme_name(clean) {
        let available = list_palettes(paths);
        let avail_str = if available.is_empty() {
            "(none)".to_string()
        } else {
            available.join(", ")
        };
        return Err(format!("Invalid theme name {name:?}. Available themes: {avail_str}"));
    }

    let path = paths.palettes_dir.join(format!("{clean}.toml"));
    if !path.is_file() {
        let palettes = list_palettes(paths);
        let avail_str = if palettes.is_empty() {
            "(none)".to_string()
        } else {
            palettes.join(", ")
        };
        let hint = suggest_palette(clean, &palettes)
            .map(|s| format!(" Did you mean '{s}'?"))
            .unwrap_or_default();
        return Err(format!("Unknown theme '{clean}'.{hint}\nAvailable themes: {avail_str}"));
    }

    let text = fs::read_to_string(&path).map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    let raw: RawPalette =
        toml::from_str(&text).map_err(|e| format!("Malformed TOML in {}: {e}", path.display()))?;

    let meta = match raw.meta {
        None => toml::map::Map::new(),
        Some(toml::Value::Table(t)) => t,
        Some(_) => return Err(format!("{}: [meta] must be a TOML table", path.display())),
    };
    let colors_raw = match raw.colors {
        None => toml::map::Map::new(),
        Some(toml::Value::Table(t)) => t,
        Some(_) => return Err(format!("{}: [colors] must be a TOML table", path.display())),
    };
    let ansi_raw = match raw.ansi {
        None => toml::map::Map::new(),
        Some(toml::Value::Table(t)) => t,
        Some(_) => return Err(format!("{}: [ansi] must be a TOML table", path.display())),
    };
    let tools_raw = match raw.tools {
        None => toml::map::Map::new(),
        Some(toml::Value::Table(t)) => t,
        Some(_) => return Err(format!("{}: [tools] must be a TOML table", path.display())),
    };

    let variant = match meta.get("variant").and_then(|v| v.as_str()) {
        Some("dark") => "dark".to_string(),
        Some("light") => "light".to_string(),
        other => {
            return Err(format!(
                "{}: meta.variant must be 'dark' or 'light', got {other:?}",
                path.display()
            ));
        }
    };

    let mut colors = BTreeMap::new();
    for key in REQUIRED_COLOR_KEYS {
        let val = colors_raw
            .get(*key)
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("Invalid hex color for {clean}.colors.{key}: missing or non-string"))?;
        colors.insert((*key).to_string(), validate_hex(val, &format!("{clean}.colors.{key}"))?);
    }

    let ansi_normal = parse_ansi_list(&ansi_raw, "normal", clean, &path)?;
    let ansi_bright = parse_ansi_list(&ansi_raw, "bright", clean, &path)?;

    let mut tools = BTreeMap::new();
    for (k, v) in tools_raw {
        let val_str = match v {
            toml::Value::String(s) => s,
            other => other.to_string(),
        };
        tools.insert(k, val_str);
    }

    let meta_name = meta
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(clean)
        .to_string();
    let display_name = meta
        .get("display_name")
        .and_then(|v| v.as_str())
        .unwrap_or(clean)
        .to_string();

    Ok(Palette {
        name: meta_name,
        display_name,
        variant,
        colors,
        ansi_normal,
        ansi_bright,
        tools,
    })
}

fn parse_ansi_list(
    ansi: &toml::map::Map<String, toml::Value>,
    key: &str,
    theme: &str,
    path: &Path,
) -> Result<Vec<String>, String> {
    let arr = ansi
        .get(key)
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("{}: ansi.{key} must be a list of 8 hex colors", path.display()))?;
    if arr.len() != 8 {
        return Err(format!("{}: ansi.{key} must be a list of 8 hex colors", path.display()));
    }
    let mut out = Vec::with_capacity(8);
    for (idx, item) in arr.iter().enumerate() {
        let s = item
            .as_str()
            .ok_or_else(|| format!("Invalid hex color for {theme}.ansi.{key}[{idx}]"))?;
        out.push(validate_hex(s, &format!("{theme}.ansi.{key}[{idx}]"))?);
    }
    Ok(out)
}

fn toml_str(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

pub fn render_palette_toml(palette: &Palette) -> Result<String, String> {
    if !is_valid_theme_name(&palette.name) {
        return Err(format!("Invalid theme name {:?}", palette.name));
    }
    if palette.variant != "dark" && palette.variant != "light" {
        return Err(format!("meta.variant must be 'dark' or 'light', got {:?}", palette.variant));
    }
    if palette.ansi_normal.len() != 8 || palette.ansi_bright.len() != 8 {
        return Err("ansi.normal and ansi.bright must each contain 8 colors".to_string());
    }

    let mut colors = BTreeMap::new();
    for key in REQUIRED_COLOR_KEYS {
        let val = palette
            .colors
            .get(*key)
            .ok_or_else(|| format!("Missing color {key}"))?;
        colors.insert(*key, validate_hex(val, &format!("{}.colors.{key}", palette.name))?);
    }
    let mut normal = Vec::with_capacity(8);
    for (i, c) in palette.ansi_normal.iter().enumerate() {
        normal.push(format!("\"{}\"", validate_hex(c, &format!("{}.ansi.normal[{i}]", palette.name))?));
    }
    let mut bright = Vec::with_capacity(8);
    for (i, c) in palette.ansi_bright.iter().enumerate() {
        bright.push(format!("\"{}\"", validate_hex(c, &format!("{}.ansi.bright[{i}]", palette.name))?));
    }

    let display = if palette.display_name.is_empty() {
        palette.name.as_str()
    } else {
        palette.display_name.as_str()
    };

    let mut lines = vec![
        "[meta]".to_string(),
        format!("name = {}", toml_str(&palette.name)),
        format!("display_name = {}", toml_str(display)),
        format!("variant = {}", toml_str(&palette.variant)),
        String::new(),
        "[colors]".to_string(),
        format!("bg = \"{}\"", colors["bg"]),
        format!("bg_alt = \"{}\"", colors["bg_alt"]),
        format!("bg_highlight = \"{}\"", colors["bg_highlight"]),
        format!("bg_crust = \"{}\"", colors["bg_crust"]),
        String::new(),
        format!("fg = \"{}\"", colors["fg"]),
        format!("fg_emphasis = \"{}\"", colors["fg_emphasis"]),
        format!("fg_bright = \"{}\"", colors["fg_bright"]),
        format!("fg_muted = \"{}\"", colors["fg_muted"]),
        format!("fg_subtle = \"{}\"", colors["fg_subtle"]),
        format!("on_accent = \"{}\"", colors["on_accent"]),
        String::new(),
        format!("cursor = \"{}\"", colors["cursor"]),
        format!("cursor_text = \"{}\"", colors["cursor_text"]),
        format!("selection_bg = \"{}\"", colors["selection_bg"]),
        format!("selection_fg = \"{}\"", colors["selection_fg"]),
        format!("border = \"{}\"", colors["border"]),
        format!("border_active = \"{}\"", colors["border_active"]),
        String::new(),
        format!("red = \"{}\"", colors["red"]),
        format!("orange = \"{}\"", colors["orange"]),
        format!("yellow = \"{}\"", colors["yellow"]),
        format!("green = \"{}\"", colors["green"]),
        format!("cyan = \"{}\"", colors["cyan"]),
        format!("blue = \"{}\"", colors["blue"]),
        format!("violet = \"{}\"", colors["violet"]),
        format!("magenta = \"{}\"", colors["magenta"]),
        String::new(),
        "[ansi]".to_string(),
        format!("normal = [{}]", normal.join(", ")),
        format!("bright = [{}]", bright.join(", ")),
        String::new(),
        "[tools]".to_string(),
    ];

    let core_tools = ["nvim_plugin", "nvim_colorscheme", "superfile_syntax", "sofka_skin"];
    for key in core_tools {
        let val = palette.tools.get(key).map(String::as_str).unwrap_or("");
        lines.push(format!("{key} = {}", toml_str(val)));
    }
    for (k, v) in &palette.tools {
        if !core_tools.contains(&k.as_str()) {
            lines.push(format!("{k} = {}", toml_str(v)));
        }
    }

    Ok(format!("{}\n", lines.join("\n")))
}

pub fn save_palette(paths: &ThemePaths, palette: &Palette, dry_run: bool) -> Result<PathBuf, String> {
    let content = render_palette_toml(palette)?;
    let path = paths.palettes_dir.join(format!("{}.toml", palette.name));
    write_text(&path, &content, dry_run)?;
    Ok(path)
}

pub fn derive_palette_colors(p: &Palette) -> Palette {
    let mut draft = p.clone();
    let bg = draft.col("bg").to_string();
    let fg = draft.col("fg").to_string();
    let is_light = draft.variant == "light";

    if is_light {
        draft.colors.insert("bg_alt".into(), nudge_hex(&bg, -0.05));
        draft.colors.insert("bg_highlight".into(), nudge_hex(&bg, -0.12));
        draft.colors.insert("bg_crust".into(), nudge_hex(&bg, -0.08));
        draft.colors.insert("fg_emphasis".into(), nudge_hex(&fg, -0.08));
        draft.colors.insert("fg_bright".into(), fg.clone());
        draft.colors.insert("fg_muted".into(), blend_hex(&bg, &fg, 0.42));
        draft.colors.insert("fg_subtle".into(), blend_hex(&bg, &fg, 0.68));
        draft.colors.insert("on_accent".into(), bg.clone());
    } else {
        draft.colors.insert("bg_alt".into(), nudge_hex(&bg, 0.08));
        draft.colors.insert("bg_highlight".into(), nudge_hex(&bg, 0.15));
        draft.colors.insert("bg_crust".into(), nudge_hex(&bg, -0.04));
        draft.colors.insert("fg_emphasis".into(), nudge_hex(&fg, 0.10));
        draft.colors.insert("fg_bright".into(), nudge_hex(&fg, 0.24));
        draft.colors.insert("fg_muted".into(), blend_hex(&bg, &fg, 0.42));
        draft.colors.insert("fg_subtle".into(), blend_hex(&bg, &fg, 0.64));
        draft.colors.insert("on_accent".into(), bg.clone());
    }

    draft.colors.insert("cursor_text".into(), bg.clone());
    draft.colors.insert("selection_bg".into(), draft.col("bg_highlight").to_string());
    draft.colors.insert("selection_fg".into(), draft.col("fg_bright").to_string());
    draft.colors.insert("border".into(), blend_hex(&bg, &fg, 0.30));
    draft.colors.insert("border_active".into(), draft.col("blue").to_string());

    let black = if is_light {
        draft.col("fg_emphasis").to_string()
    } else {
        draft.col("bg_alt").to_string()
    };
    draft.ansi_normal = vec![
        black,
        draft.col("red").to_string(),
        draft.col("green").to_string(),
        draft.col("yellow").to_string(),
        draft.col("blue").to_string(),
        draft.col("magenta").to_string(),
        draft.col("cyan").to_string(),
        fg,
    ];

    let step = if is_light { -0.08 } else { 0.08 };
    draft.ansi_bright = vec![
        draft.col("fg_muted").to_string(),
        nudge_hex(draft.col("red"), step),
        nudge_hex(draft.col("green"), step),
        nudge_hex(draft.col("yellow"), step),
        nudge_hex(draft.col("blue"), step),
        nudge_hex(draft.col("violet"), step),
        nudge_hex(draft.col("cyan"), step),
        draft.col("fg_bright").to_string(),
    ];
    draft
}

pub fn write_text(path: &Path, content: &str, dry_run: bool) -> Result<(), String> {
    if dry_run {
        println!("[dry-run] write {}", path.display());
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("Failed writing {}: {e}", path.display()))
}
