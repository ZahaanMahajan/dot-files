mod apply;
mod palette;
mod tui;

use clap::{Parser, Subcommand, ValueEnum};
use palette::{ThemePaths, ThemeState, list_palettes, load_palette, load_state};
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(name = "theme", about = "Manage unified dotfiles theme.")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Show active theme and settings.
    Status,
    /// List available palettes.
    List,
    /// Re-apply current.toml across all tools.
    Apply {
        #[arg(long)]
        dry_run: bool,
    },
    /// Switch active theme and apply across all tools.
    Set {
        /// Palette name under ~/.config/themes/palettes/
        name: String,
        #[arg(long, value_enum)]
        transparent: Option<TransFlag>,
        #[arg(long)]
        opacity: Option<f64>,
        #[arg(long)]
        blur: Option<u32>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Set or toggle shared background transparency.
    Transparent {
        #[arg(value_enum, default_value_t = TransFlag::Toggle)]
        mode: TransFlag,
        #[arg(long)]
        opacity: Option<f64>,
        #[arg(long)]
        blur: Option<u32>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Set Kitty background blur radius (0 disables blur).
    Blur {
        /// Blur radius (0..=128), e.g. 32
        value: u32,
        #[arg(long)]
        dry_run: bool,
    },
    /// Launch the interactive Theme Studio TUI.
    #[command(visible_aliases = ["ui", "studio"])]
    Tui,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum TransFlag {
    On,
    Off,
    Toggle,
}

fn resolve_transparency(current: bool, flag: Option<TransFlag>) -> bool {
    match flag {
        Some(TransFlag::On) => true,
        Some(TransFlag::Off) => false,
        Some(TransFlag::Toggle) => !current,
        None => current,
    }
}

fn run() -> Result<i32, String> {
    let mut raw: Vec<String> = std::env::args().collect();
    let known = [
        "status",
        "list",
        "apply",
        "set",
        "transparent",
        "blur",
        "tui",
        "ui",
        "studio",
        "help",
        "-h",
        "--help",
    ];
    if raw.len() > 1 && !known.contains(&raw[1].as_str()) && !raw[1].starts_with('-') {
        raw.insert(1, "set".to_string());
    }

    let cli = Cli::parse_from(raw);
    let paths = ThemePaths::discover()?;

    match cli.command {
        None | Some(Commands::Status) => {
            let state = load_state(&paths)?;
            let palette = load_palette(&paths, &state.theme)?;
            println!(
                "theme={} ({}, {}) transparent={} opacity={:.2} blur={}",
                palette.name,
                palette.display_name,
                palette.variant,
                state.transparent,
                state.opacity,
                state.blur
            );
            Ok(0)
        }
        Some(Commands::List) => {
            let state = load_state(&paths)?;
            for name in list_palettes(&paths) {
                let marker = if name == state.theme { '*' } else { ' ' };
                println!("{marker} {name}");
            }
            Ok(0)
        }
        Some(Commands::Apply { dry_run }) => {
            let state = load_state(&paths)?;
            let palette = apply::apply_theme(&paths, &state, dry_run, false)?;
            println!(
                "Applied '{}' (transparent={})",
                palette.name, state.transparent
            );
            Ok(0)
        }
        Some(Commands::Set {
            name,
            transparent,
            opacity,
            blur,
            dry_run,
        }) => {
            let state = load_state(&paths)?;
            let next_state = ThemeState {
                theme: name,
                transparent: resolve_transparency(state.transparent, transparent),
                opacity: opacity.unwrap_or(state.opacity),
                blur: blur.unwrap_or(state.blur),
            }
            .validated()?;
            let palette = apply::apply_theme(&paths, &next_state, dry_run, false)?;
            println!(
                "Switched theme to '{}' (transparent={})",
                palette.name, next_state.transparent
            );
            Ok(0)
        }
        Some(Commands::Transparent {
            mode,
            opacity,
            blur,
            dry_run,
        }) => {
            let state = load_state(&paths)?;
            let next_state = ThemeState {
                theme: state.theme,
                transparent: resolve_transparency(state.transparent, Some(mode)),
                opacity: opacity.unwrap_or(state.opacity),
                blur: blur.unwrap_or(state.blur),
            }
            .validated()?;
            let palette = apply::apply_theme(&paths, &next_state, dry_run, false)?;
            println!(
                "Transparency {} (opacity={:.2}, blur={}, theme={})",
                if next_state.transparent { "ON" } else { "OFF" },
                next_state.effective_opacity(),
                next_state.effective_blur(),
                palette.name
            );
            Ok(0)
        }
        Some(Commands::Blur { value, dry_run }) => {
            let state = load_state(&paths)?;
            let next_state = ThemeState {
                theme: state.theme,
                transparent: if value > 0 { true } else { state.transparent },
                opacity: state.opacity,
                blur: value,
            }
            .validated()?;
            let palette = apply::apply_theme(&paths, &next_state, dry_run, false)?;
            println!(
                "Kitty blur={} (effective={}, transparent={}, theme={})",
                next_state.blur,
                next_state.effective_blur(),
                next_state.transparent,
                palette.name
            );
            Ok(0)
        }
        Some(Commands::Tui) => tui::run_tui(paths),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::from(1)
        }
    }
}
