# Plan — Unified Multi-Theme Configuration

> Living implementation roadmap for `/home/zahaan/.config`. Kept in sync with [context.md](file:///home/zahaan/.config/context.md).

## Architecture Overview

```text
~/.config/themes/
├── Cargo.toml                # Rust crate (ratatui-core/widgets/crossterm, clap, serde, toml, strsim)
├── Cargo.lock                # Locked offline dependency graph
├── src/
│   ├── main.rs               # clap CLI entrypoint (`theme <name>`, `status`, `list`, `tui`)
│   ├── palette.rs            # Palette schema, validation, TOML I/O, color derivation, fuzzy match
│   ├── apply.rs              # 9 tool config generators, utimensat + async tmux live reload
│   └── tui.rs                # ratatui Theme Studio TUI (live sync, mouse, inline hex editor)
├── current.toml              # Active theme name + shared transparent & opacity flags
├── bin/
│   ├── theme                 # Wrapper invoking release binary (auto-builds if absent)
│   └── theme-tui             # Launches `theme tui`
├── shell.sh                  # Bash PATH & helper snippet sourced from ~/.bashrc
└── palettes/                 # 26 canonical theme TOML palettes (22 dark, 4 light)
        │
        ├──▶ alacritty/theme.toml               (imported via [general] import in alacritty.toml)
        ├──▶ kitty/theme.conf                   (included in kitty.conf; live via SIGUSR1 + kitten @)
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
### Phase 8 — Rust Rewrite (CLI + `ratatui` TUI)
- [x] Rewrite `apply.py` + `tui.py` as compiled Rust crate (`themes/Cargo.toml`, `src/{main,palette,apply,tui}.rs`) using offline-cached `ratatui-core`/`ratatui-widgets`/`ratatui-crossterm`, `crossterm`, `clap`, `serde`, `toml`, `regex`, `strsim`, `libc`.
- [x] Replace `tmux` blocking reload during TUI live-sync with non-blocking background thread + `libc::utimensat` for WezTerm, add mouse click/wheel support, ignore `/themes/target/` in `.gitignore`, and update `bin/theme` & `shell.sh`.
- [x] Benchmark Rust binary vs Python, verify all CLI error paths, all 26 palettes, and live PTY `ratatui` TUI round-trip, then remove `apply.py`, `tui.py`, and `__pycache__`.

### Phase 9 — Kitty Terminal Integration
- [x] Create `kitty/kitty.conf` (`PlemolJP Console NF`, `15.0`, beam cursor, `120x40`, Wayland `titlebar-only` + `background` titlebar color, powerline bottom tab bar, `dynamic_background_opacity`, `socket-only` remote control, `include theme.conf`).
- [x] Add `render_kitty` and `SIGUSR1` + `kitten @ set-background-opacity` live reload in `themes/src/apply.rs`.
- [x] Add `xterm-kitty` to `tmux.conf` `terminal-features`/`terminal-overrides` for 24-bit TrueColor inside tmux, and validate all 26 palettes with Kitty's config parser.
