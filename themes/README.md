# Unified Theme Engine (`~/.config/themes`)

Single source of truth for theming **Alacritty**, **WezTerm**, **tmux**, **Neovim**, **Starship**, **Superfile**, **K9s**, **Sofka**, and **htop**.

## Usage

```bash
# Show active theme and transparency state
~/.config/themes/bin/theme status

# List available palettes
~/.config/themes/bin/theme list

# Switch theme across all 9 components
~/.config/themes/bin/theme gruvbox-dark

# Toggle or set shared background transparency
~/.config/themes/bin/theme transparent toggle
~/.config/themes/bin/theme transparent on --opacity 0.92

# Re-apply current.toml after editing a palette file
~/.config/themes/bin/theme apply
```

To expose `theme`, `themes`, and `toggle-transparency` in your shell, source [shell.sh](file:///home/zahaan/.config/themes/shell.sh) from `~/.bashrc` or copy it into `~/.aliases.d/`.

## Adding a New Theme

1. Copy any file in `palettes/` (for example `palettes/solarized-osaka.toml`) to `palettes/<name>.toml`.
2. Update `[meta]`, `[colors]`, `[ansi]`, and `[tools]`.
3. Run `~/.config/themes/bin/theme <name>`.
