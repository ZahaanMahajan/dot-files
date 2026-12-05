# Unified Theme Engine (`~/.config/themes`)

Rust CLI + `ratatui` Theme Studio TUI serving as a single source of truth for **Alacritty**, **Kitty**, **WezTerm**, **tmux**, **Neovim**, **Starship**, **Superfile**, **K9s**, **Sofka**, and **htop**.

## Interactive Theme Studio TUI

```bash
theme ui        # or: theme tui / theme studio / theme-tui
```

- **Browse & live-switch**: `↑`/`↓`, `j`/`k`, `PgUp`/`PgDn`, or mouse click/wheel navigates themes and applies them in real time (`v` toggles live sync, `Enter` applies immediately, `u` reverts to your starting theme, `/` filters).
- **Create & write themes**:
  - `n` opens the New Theme dialog (slug, display name, clone base, dark/light) and launches the built-in **Theme Editor**.
  - `e` edits the highlighted theme in the built-in editor (`Enter` edits a hex color/field, `[` / `]` darkens/lightens by 6%, `a` auto-derives surfaces & ANSI 0–15 from core colors, `s` saves & applies live, `O` opens the TOML file in `nvim`).
  - `d` deletes a palette (with confirmation).
- **Transparency**: `t` toggles transparency everywhere; `+` / `-` adjusts opacity.

## CLI Usage

```bash
theme status                          # show active theme, variant, transparency, opacity
theme list                            # list available palettes (* marks active)
theme gruvbox-dark                    # switch theme across all 9 components
theme transparent toggle              # toggle transparency everywhere
theme transparent on --opacity 0.92   # enable transparency with custom opacity
theme apply                           # re-apply current.toml after editing a palette file
```

## Building from Source

```bash
cargo build --release --offline --manifest-path ~/.config/themes/Cargo.toml
```

[shell.sh](file:///home/zahaan/.config/themes/shell.sh) is sourced from `~/.bashrc` so `theme`, `theme-tui`, `themes`, and `toggle-transparency` use `~/.config/themes/target/release` directly (with `~/.config/themes/bin` auto-building if the binary is absent on a fresh clone).
