# dotfiles

A multi-themed terminal, editor, and DevOps workspace driven from a **single source of truth** under [`themes/`](themes/README.md), paired with **`PlemolJP Console NF`** and a **Vim-style** keyboard workflow.

![Unified Theme Switching Demo](assets/config.gif)

---

## Theme Showcase

Switch between **26 built-in themes** (`22` dark, `4` light) or write your own live inside **Theme Studio** (`theme ui`), keeping every terminal, prompt, multiplexer, editor, and TUI in sync:

### Dark Themes (22)

| 0x96f (`0x96f`) | Ayu Dark (`ayu-dark`) |
| :---: | :---: |
| ![0x96f](assets/01-0x96f.png) | ![Ayu Dark](assets/02-ayu-dark.png) |

| Catppuccin Frappe (`catppuccin-frappe`) | Catppuccin Macchiato (`catppuccin-macchiato`) |
| :---: | :---: |
| ![Catppuccin Frappe](assets/03-catppuccin-frappe.png) | ![Catppuccin Macchiato](assets/05-catppuccin-macchiato.png) |

| Catppuccin Mocha (`catppuccin-mocha`) | Dracula (`dracula`) |
| :---: | :---: |
| ![Catppuccin Mocha](assets/06-catppuccin-mocha.png) | ![Dracula](assets/07-dracula.png) |

| Everforest Dark (`everforest-dark`) | Gruvbox Dark Hard (`gruvbox-dark`) |
| :---: | :---: |
| ![Everforest Dark](assets/08-everforest-dark.png) | ![Gruvbox Dark Hard](assets/09-gruvbox-dark.png) |

| Kanagawa Dragon (`kanagawa-dragon`) | Kanagawa Wave (`kanagawa-wave`) |
| :---: | :---: |
| ![Kanagawa Dragon](assets/11-kanagawa-dragon.png) | ![Kanagawa Wave](assets/12-kanagawa-wave.png) |

| Monokai Pro (`monokai-pro`) | Nightfox (`nightfox`) |
| :---: | :---: |
| ![Monokai Pro](assets/13-monokai-pro.png) | ![Nightfox](assets/14-nightfox.png) |

| Nord (`nord`) | One Dark (`onedark`) |
| :---: | :---: |
| ![Nord](assets/15-nord.png) | ![One Dark](assets/16-onedark.png) |

| Oxocarbon (`oxocarbon`) | Poimandres (`poimandres`) |
| :---: | :---: |
| ![Oxocarbon](assets/17-oxocarbon.png) | ![Poimandres](assets/18-poimandres.png) |

| Rose Pine (`rose-pine`) | Rose Pine Moon (`rose-pine-moon`) |
| :---: | :---: |
| ![Rose Pine](assets/19-rose-pine.png) | ![Rose Pine Moon](assets/21-rose-pine-moon.png) |

| Solarized Osaka (`solarized-osaka`) | Tokyo Night (`tokyonight`) |
| :---: | :---: |
| ![Solarized Osaka](assets/22-solarized-osaka.png) | ![Tokyo Night](assets/23-tokyonight.png) |

| Tokyo Night Storm (`tokyonight-storm`) | Vesper (`vesper`) |
| :---: | :---: |
| ![Tokyo Night Storm](assets/25-tokyonight-storm.png) | ![Vesper](assets/26-vesper.png) |

### Light Themes (4)

| Catppuccin Latte (`catppuccin-latte`) | Gruvbox Light (`gruvbox-light`) |
| :---: | :---: |
| ![Catppuccin Latte](assets/04-catppuccin-latte.png) | ![Gruvbox Light](assets/10-gruvbox-light.png) |

| Rose Pine Dawn (`rose-pine-dawn`) | Tokyo Night Day (`tokyonight-day`) |
| :---: | :---: |
| ![Rose Pine Dawn](assets/20-rose-pine-dawn.png) | ![Tokyo Night Day](assets/24-tokyonight-day.png) |

---

## How the Single Source of Truth Works

Instead of editing colors in 10 separate config formats, every component reads generated fragments produced by a compiled **Rust CLI + `ratatui` TUI** (`themes/`):

```text
themes/current.toml + themes/palettes/<name>.toml
                        │
                        ▼
             theme (Rust CLI / TUI)
                        │
   ┌────────────────────┼────────────────────┐
   ▼                    ▼                    ▼
Terminals          Shell & Editor          TUIs
• Alacritty        • tmux                  • Superfile
• Kitty            • Starship              • K9s
• WezTerm          • Neovim                • Sofka
                                           • htop
```

- **Live reloads**: Alacritty, Kitty (`SIGUSR1` + `kitten @`), WezTerm, `tmux` (`source-file`), and Starship update immediately; open Neovim windows auto-reload on focus (`FocusGained`) or via `:ThemeReload`.
- **Shared transparency**: One toggle updates window opacity and TUI background transparency across all supported tools together.

---

## Theme Studio & CLI Quick Start

### CLI Commands

```bash
theme ui                              # Launch the interactive ratatui Theme Studio
themes                                # List all 26 available palettes
theme status                          # Show active theme, variant, and opacity
theme gruvbox-dark                    # Switch all 10 components at once
toggle-transparency                   # Toggle shared background transparency
theme transparent on --opacity 0.92   # Enable transparency with custom opacity
theme apply                           # Re-apply current.toml after palette edits
```

### Theme Studio Keybindings (`theme ui`)

| Key | Action |
| :--- | :--- |
| `↑` / `↓`, `j` / `k`, `PgUp` / `PgDn`, Mouse | Browse palettes with real-time terminal preview & sync |
| `Enter` / `v` / `u` | Apply immediately / toggle Live Sync / revert to starting theme |
| `/` | Filter themes by name |
| `n` / `e` / `d` | Create new theme (from base) / open built-in color editor / delete |
| `Enter` / `[` `]` / `a` / `s` *(in editor)* | Edit hex/text / darken or lighten 6% / auto-derive ANSI & surfaces / save & apply |
| `O` | Open the active palette TOML directly in `nvim` |
| `t` / `+` `-` | Toggle transparency / adjust opacity by 5% |

<details>
<summary>All 26 Included Themes (22 Dark · 4 Light)</summary>

- **Dark (22)**: `0x96f`, `ayu-dark`, `catppuccin-frappe`, `catppuccin-macchiato`, `catppuccin-mocha`, `dracula`, `everforest-dark`, `gruvbox-dark`, `kanagawa-dragon`, `kanagawa-wave`, `monokai-pro`, `nightfox`, `nord`, `onedark`, `oxocarbon`, `poimandres`, `rose-pine`, `rose-pine-moon`, `solarized-osaka`, `tokyonight`, `tokyonight-storm`, `vesper`
- **Light (4)**: `catppuccin-latte`, `gruvbox-light`, `rose-pine-dawn`, `tokyonight-day`

</details>

---

## Contents

| Component | Description | Config |
| :--- | :--- | :--- |
| [Themes](themes/README.md) | Single-source-of-truth Rust theme engine, 26 palettes & `ratatui` Theme Studio | [`themes/`](themes/README.md) |
| [Alacritty](alacritty/alacritty.toml) | GPU terminal with `PlemolJP Console NF` importing generated `theme.toml` | [`alacritty/alacritty.toml`](alacritty/alacritty.toml) |
| [Kitty](kitty/kitty.conf) | GPU terminal with powerline tabs, remote control & `SIGUSR1` live reload | [`kitty/kitty.conf`](kitty/kitty.conf) |
| [WezTerm](wezterm/README.md) | GPU terminal loading `theme.lua` with automatic reload watch | [`wezterm/wezterm.lua`](wezterm/wezterm.lua) |
| [Neovim](nvim/README.md) | `lazy.nvim` IDE with modular LSPs, Treesitter, Diffview, Lazygit & `zahaan.theme` | [`nvim/`](nvim/README.md) |
| [tmux](tmux/README.md) | TrueColor multiplexer (`RGB`/`Tc`/`Su`), Vim pane keys & synced statusline | [`tmux/tmux.conf`](tmux/tmux.conf) |
| [Starship](starship/README.md) | Nerd Font + Kubernetes prompt powered by generated `[palettes.current]` | [`starship/base.toml`](starship/base.toml) |
| [Superfile](superfile/README.md) | Multi-panel Vim file manager (`spf`) with synced `current` theme & previews | [`superfile/`](superfile/README.md) |
| [K9s](k9s/config.yaml) | Kubernetes TUI wired to generated `k9s/skins/current.yaml` | [`k9s/config.yaml`](k9s/config.yaml) |
| [Sofka](sofka/config.toml) | Rust Kubernetes TUI with synced `[skin]` & `[skin.colors]` | [`sofka/config.toml`](sofka/config.toml) |
| [htop](htop/htoprc) | Process viewer following terminal ANSI colors (`color_scheme` dark/light) | [`htop/htoprc`](htop/htoprc) |
| [KMonad](kmonad/README.md) | System-level keyboard remapper (`Caps`/`Ctrl` hold -> `HJKL` arrows) | [`kmonad/`](kmonad/README.md) |
| [Bash Files](bashfiles/README.md) | Versioned snapshots of modular shell aliases (`~/.aliases.d/`) | [`bashfiles/`](bashfiles/README.md) |

---

## Tool Highlights

- **Terminals ([Alacritty](alacritty/alacritty.toml), [Kitty](kitty/kitty.conf), [WezTerm](wezterm/README.md))**: Shared **`PlemolJP Console NF`** font, synchronized color palettes, and unified background opacity.
- **[Neovim](nvim/README.md)**: Built on `lazy.nvim` with core LSPs (`ts_ls`, `yamlls`/Helm, CSS, HTML, Angular, Lua), modular `extras/lang/` packs (`dartls`, `gopls`, `pyright`, `rust_analyzer`), centralized `zahaan.core.icons` and `zahaan.core.keymaps`, Treesitter, Telescope, `noice.nvim`, `diffview.nvim`, `Snacks.lazygit` (`nvim-remote` sync), and `lualine`. `zahaan.theme` loads curated colorschemes when selected or renders a full pure-Lua palette (`zahaan-palette`) offline, with `:ThemeReload` and `FocusGained` auto-reload.
- **[tmux](tmux/README.md)**: Configured with `tmux-256color` and full 24-bit TrueColor (`RGB`/`Tc`) + undercurl passthrough for Alacritty, Kitty, and WezTerm, Vim pane navigation (`prefix + h/j/k/l`), and a powerline status bar synced with the active theme.
- **[Starship](starship/README.md)**: Combines [starship/base.toml](starship/base.toml) (Nerd Font glyphs + Kubernetes context/namespace) with generated `[palettes.current]` so every prompt segment emits exact theme colors.
- **[Superfile](superfile/README.md), [K9s](k9s/config.yaml), [Sofka](sofka/config.toml) & [htop](htop/htoprc)**: All TUI tools track the active theme and transparency state cleanly while preserving functional keybinds, aliases, and meter layouts.
- **[KMonad](kmonad/README.md) & [Bash Files](bashfiles/README.md)**: Dual-purpose `Caps Lock` / `Left Ctrl` Vim navigation layer (`kmonad`) plus 21 modular alias files managed with `backupbash` snapshots under `bashfiles/`.

---

## Setup & Dependencies

### Prerequisites

| Dependency | Used by |
| :--- | :--- |
| **PlemolJP Console NF** (Nerd Font) | Alacritty, Kitty, WezTerm, Neovim, tmux, Starship, Superfile |
| **Rust toolchain (`rustc` / `cargo` 1.88+)** | Building [`themes/`](themes/Cargo.toml) (`theme` CLI & `ratatui` TUI) |
| **Neovim 0.11+** | Core editor (`vim.lsp.config` / `vim.lsp.enable`) |
| **Node.js 18+**, **`ripgrep` (`rg`)**, **`fd`** | Neovim LSP servers & Telescope search |
| **`lazygit`**, **`git-delta`** | In-editor Git TUI (`<leader>gg`) & syntax-highlighted diffs |
| **Starship**, **tmux**, **Superfile (`spf`)**, **K9s**, **Sofka**, **htop** | Shell & TUI components |
| **`uinput`** kernel module | KMonad |

### Quick Install

```bash
# 1. Clone into ~/.config
git clone <your-repo-url> ~/.config

# 2. Build the unified theme engine (uses Cargo.lock)
cargo build --release --offline --manifest-path ~/.config/themes/Cargo.toml

# 3. Load CLI helpers (`theme`, `theme-tui`, `themes`, `toggle-transparency`) in ~/.bashrc
echo '[ -f "$HOME/.config/themes/shell.sh" ] && source "$HOME/.config/themes/shell.sh"' >> ~/.bashrc
source ~/.bashrc

# 4. Launch Theme Studio or apply a theme directly
theme ui
```
