# Unified Theme Engine (`~/.config/themes`)

Single source of truth for theming **Alacritty**, **WezTerm**, **tmux**, **Neovim**, **Starship**, **Superfile**, **K9s**, **Sofka**, and **htop**.

## Interactive Theme Studio TUI

```bash
theme ui        # or: theme tui / theme studio / theme-tui
```

- **Browse & live-switch**: `↑`/`↓` or `j`/`k` navigates themes and applies them in real time (`v` toggles live sync, `Enter` applies immediately, `u` reverts to your starting theme, `/` filters).
- **Create & write themes**:
  - `n` opens the New Theme dialog (name, display name, clone base, dark/light) and launches the built-in **Theme Editor**.
  - `e` edits the highlighted theme in the built-in editor (`Enter` edits a hex color/field, `[` / `]` darkens/lightens by 6%, `a` auto-derives surfaces & ANSI 0–15 from core colors, `s` saves & applies live, `O` opens the TOML file in `nvim`).
  - `d` deletes a palette (with confirmation).
- **Transparency**: `t` toggles transparency everywhere; `+` / `-` adjusts opacity.

## CLI Usage

```bash
# Show active theme and transparency state
theme status

# List available palettes
theme list

# Switch theme across all 9 components
theme gruvbox-dark

# Toggle or set shared background transparency
theme transparent toggle
theme transparent on --opacity 0.92

# Re-apply current.toml after editing a palette file
theme apply
```

[shell.sh](file:///home/zahaan/.config/themes/shell.sh) is sourced from `~/.bashrc` so `theme`, `theme-tui`, `themes`, and `toggle-transparency` are directly on `PATH`.
