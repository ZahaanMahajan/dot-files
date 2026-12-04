# Plan — Unified Multi-Theme Configuration

> Living implementation roadmap for `/home/zahaan/.config`. Kept in sync with [context.md](file:///home/zahaan/.config/context.md).

## Architecture Overview

```text
~/.config/themes/
├── current.toml              # Active theme name + shared transparent & opacity flags
├── apply.py                  # Python 3 stdlib (tomllib) generator + live-reload dispatcher
├── bin/theme                 # CLI entrypoint (`theme <name>`, `theme list`, `theme transparent`)
├── shell.sh                  # Optional bash PATH/alias snippet for ~/.bashrc or ~/.aliases.d/
└── palettes/
    ├── solarized-osaka.toml
    ├── gruvbox-dark.toml
    ├── tokyonight.toml
    ├── catppuccin-mocha.toml
    ├── rose-pine.toml
    └── catppuccin-latte.toml
        │
        ├──▶ alacritty/theme.toml               (imported via [general] import in alacritty.toml)
        ├──▶ wezterm/theme.lua                  (loaded via dofile in wezterm.lua; live-reloaded)
        ├──▶ tmux/theme.conf                    (sourced in tmux.conf; live via tmux source-file)
        ├──▶ nvim/lua/zahaan/theme_current.lua  (consumed by zahaan.theme + plugin specs)
        ├──▶ starship/starship.toml             ([palettes.current] + starship/base.toml)
        ├──▶ superfile/theme/current.toml       (referenced by theme = "current" in config.toml)
        ├──▶ k9s/skins/current.yaml             (referenced by ui.skin: current in config.yaml)
        ├──▶ sofka/config.toml                  (surgical update of [skin] & [skin.colors])
        └──▶ htop/htoprc                        (in-place color_scheme=0/3 patch; inherits ANSI)
```

---

## Phased Implementation Plan

### Phase 0 — Design Alignment
- [x] Audit all 9 component configurations and document mismatches in `context.md`.
- [x] Select hybrid Neovim strategy (curated plugin when active + palette surface pinning + pure-Lua fallback + `:ThemeReload` / `FocusGained`).
- [x] Select `starship/base.toml` preserving `nerd-font-symbols` + `[kubernetes]` layout with generated `[palettes.current]`.
- [x] Centralize `transparent` and `opacity` in `themes/current.toml`.
- [x] Include 6 initial palettes (`solarized-osaka`, `gruvbox-dark`, `tokyonight`, `catppuccin-mocha`, `rose-pine`, `catppuccin-latte`) and `themes/bin/theme` CLI.

### Phase 1 — Core Theme Registry & Generator (`~/.config/themes/`)
- [x] Create `themes/current.toml`, `themes/palettes/*.toml` (6 palettes), `themes/apply.py`, `themes/bin/theme`, `themes/shell.sh`, and `themes/README.md`.
- [x] Implement hex/schema validation, `--dry-run`, surgical TOML/YAML/ini updaters, and live-reload hooks.

### Phase 2 — Terminal Emulators
- [x] **Alacritty**: Move `[colors.*]` and `[window] opacity` into generated `alacritty/theme.toml`; import under `[general]` in `alacritty/alacritty.toml`.
- [x] **WezTerm**: Refactor `wezterm/wezterm.lua` to load `wezterm/theme.lua` with `add_to_config_reload_watch_list` and mtime touch reload.

### Phase 3 — Multiplexer, Prompt & System Monitor
- [x] **tmux**: Remove conflicting inline Gruvbox section from `tmux/tmux.conf`; source generated `tmux/theme.conf`; live-reload active sessions via `tmux source-file`.
- [x] **Starship**: Split static prompt structure into `starship/base.toml` and generate `starship/starship.toml` with `[palettes.current]`.
- [x] **htop**: Patch `color_scheme=` in-place inside `htop/htoprc` (`0` dark, `3` light) without disturbing user meters/columns.

### Phase 4 — Neovim Unified Theming
- [x] Generate `nvim/lua/zahaan/theme_current.lua` and implement `nvim/lua/zahaan/theme.lua`.
- [x] Refactor `colors.lua`, `filename.lua`, `lualine-nvim.lua`, `noice.lua`, `nvim-tree.lua`, and `nvim-lspconfig.lua` to read from `zahaan.theme` with zero hardcoded theme hexes.

### Phase 5 — TUI Applications (Superfile, K9s, Sofka)
- [x] **Superfile**: Generate `superfile/theme/current.toml` and update `theme = "current"` and `transparent_background` in `superfile/config.toml`.
- [x] **K9s**: Generate `k9s/skins/current.yaml` and set `ui.skin: current` in `k9s/config.yaml`.
- [x] **Sofka**: Surgically update `[skin]` and `[skin.colors]` in `sofka/config.toml` while preserving functional settings.

### Phase 6 — Verification
- [x] Verify TOML/YAML/Lua syntax and `theme set` across all 6 palettes.
- [x] Verify `sofka info --offline` (zero validation warnings across all 6 themes), `starship print-config` & `starship prompt`, `tmux` config load, `wezterm show-keys`, `nvim` headless `zahaan.theme` execution, transparency toggle, and `htoprc` `color_scheme` switching.
- [x] User step (outside `/home/zahaan/.config`): source `~/.config/themes/shell.sh` from `~/.bashrc` (and remove stale `toggle-transparency()` from `~/.aliases.d/21-extras.sh`).

### Phase 7 — Interactive Theme Studio TUI
- [x] Add `render_palette_toml` / `save_palette` and `tui`/`ui`/`studio` subcommands to `themes/apply.py` (with quiet live reload during TUI).
- [x] Implement zero-dependency 24-bit TrueColor TUI (`themes/tui.py`, `themes/bin/theme-tui`) with selectable palette list, live terminal sync (debounced `j/k` + `Enter` + `u` undo), transparency/opacity controls, New Theme modal (`n`), built-in field/hex editor (`e`, `[`/`]` shade nudges, `a` auto-derive), `$EDITOR` (`O`) handoff, and delete confirmation (`d`).
- [x] Verify headless render geometry, editor round-trip, and live PTY interaction (`theme tui`).
- [x] Expand theme catalog to 26 unique palettes (`22` dark, `4` light), enrich Neovim `zahaan.theme` (`zahaan-palette` + 10 curated plugins), add `PgUp`/`PgDn` + position counter in `tui.py`, and verify all 26 themes across all 9 components.
