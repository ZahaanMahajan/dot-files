# Neovim Configuration

A modular Neovim configuration built on **lazy.nvim**, synced across 26 themes via **`zahaan.theme`**, with centralized icons ([`core/icons.lua`](lua/zahaan/core/icons.lua)), a single-source-of-truth keymap registry ([`core/keymaps.lua`](lua/zahaan/core/keymaps.lua)), and per-language LSP packs under [`plugins/extras/lang/`](lua/zahaan/plugins/extras/lang/). The leader key is `Space`.

---

## Requirements

| Dependency | Minimum version | Why |
|---|---|---|
| **Neovim** | 0.11+ | Required for `vim.lsp.config` / `vim.lsp.enable` and `vim.hl.on_yank` |
| **git** | any | `lazy.nvim` plugin management & `diffview.nvim` / `git.nvim` |
| **Node.js** | 18+ | Required by Mason LSP servers (`ts_ls`, `angularls`, `pyright`, etc.) |
| **gcc / make** | any | Compiles Treesitter parsers and `telescope-fzf-native` |
| **Nerd Font** | any | Icons (`PlemolJP Console NF` recommended) |
| **ripgrep** (`rg`) | any | Powers Telescope `live_grep` |
| **fd** | any | Speeds up Telescope file search |
| **Dart / Go SDK** *(optional)* | any | `dart` binary for `dartls`; `go` for `gopls` |
| **`lazygit` / `git-delta`** *(optional)* | any | In-editor Git TUI (`<leader>gg`) |

---

## First Launch

1. Make sure this directory is at `~/.config/nvim/`.
2. Launch `nvim`.
3. **lazy.nvim** bootstraps automatically and installs all plugins listed in `lazy-lock.json`.
4. Quit and reopen Neovim once so Mason finishes installing configured LSP servers (`angularls`, `lua_ls`, `ts_ls`, `cssls`, `html`, `gopls`, `pyright`) and formatters (`prettier`, `stylua`, `eslint_d`, `prettierd`).

---

## Directory Structure

```text
~/.config/nvim/
├── init.lua                         # Entry point — loads core & lazy
├── lazy-lock.json                   # Pinned plugin versions
└── lua/
    └── zahaan/
        ├── core/
        │   ├── init.lua             # Loads settings.lua and keymaps.lua
        │   ├── settings.lua         # Vim options (tabs, clipboard, search, borders)
        │   ├── keymaps.lua          # Single source of truth for all general & plugin keymaps
        │   └── icons.lua            # Centralized Nerd Font glyphs (diagnostics, kinds, git, dap)
        ├── lazy.lua                 # Bootstraps lazy.nvim (imports plugins + extras/lang)
        ├── theme.lua                # Runtime theme loader, highlights, and live reload
        └── plugins/
            ├── bufferline.lua       # Tabline (tabs mode)
            ├── colors.lua           # Theme plugin specs + zahaan.theme anchor
            ├── comment.lua          # Treesitter-aware commenting
            ├── editor.lua           # Flash, diffview.nvim, git.nvim
            ├── filename.lua         # incline.nvim floating filename badge
            ├── indent.lua           # indent-blankline.nvim (scope start/end + guides)
            ├── lualine.lua          # Minimal global statusline
            ├── mason.lua            # Mason + mason-lspconfig + mason-tool-installer
            ├── nleaf.lua            # Leaf terminal Markdown preview (raw editing)
            ├── noice.lua            # Cmdline popup, LSP doc borders & nvim-notify
            ├── none-ls.lua          # Format-on-save (prettierd, stylua)
            ├── nvim-autopairs.lua   # Treesitter-aware auto-pairs
            ├── nvim-cmp.lua         # Autocompletion + LuaSnip
            ├── nvim-lspconfig.lua   # Core LSPs + merges extras/lang/*.lua
            ├── nvim-tree.lua        # File explorer sidebar (disabled by default)
            ├── telescope.lua        # Fuzzy finder + fzf-native + file-browser
            ├── terminal.lua         # toggleterm.nvim (horizontal, float, vertical)
            ├── treesitter.lua       # AST syntax highlighting & indentation
            ├── ui.lua               # snacks.nvim (dashboard + Lazygit nvim-remote sync)
            └── extras/lang/         # Modular per-language LSP + Mason + Treesitter packs
                ├── dart.lua         # Dart / Flutter (dartls)
                ├── go.lua           # Go (gopls)
                ├── python.lua       # Python (pyright)
                └── rust.lua         # Rust (rust_analyzer + crates.nvim)
```

---

## Core Settings (`settings.lua`)

| Setting | Value | Effect |
|---|---|---|
| `mapleader` | `Space` | Leader key for all `<leader>` mappings |
| `clipboard` | `"unnamedplus"` | Sync with system clipboard (plus OSC 52 fallback over SSH) |
| `number` / `relativenumber` | `true` | Hybrid line numbers |
| `expandtab` / `shiftwidth` / `tabstop` | `true` / `4` / `4` | 4-space indentation |
| `scrolloff` | `12` | Keep 12 lines visible above/below cursor |
| `wrap` | `false` | Disable line wrapping |
| `ignorecase` | `true` | Case-insensitive searching |
| `smartindent` | `true` | Smart auto-indentation on new lines |
| `hlsearch` | `true` | Highlight search matches (cleared with `<Esc>` or `q`) |
| `laststatus` | `3` | Global statusline across splits |
| `cmdheight` | `0` | Hide command-line row when idle (pairs with `noice.nvim`) |
| `splitbelow` / `splitright` | `true` | Open horizontal splits below, vertical splits right |
| `inccommand` | `"split"` | Live preview for `:substitute` |
| `fillchars` | box-drawing `─ │ ┬ ┴ ├ ┤ ┼` | Clean borders between window splits |

---

## Plugins Overview

### Theme & Live Reload (`colors.lua`, `theme.lua`)
- Reads `../themes/current.toml` and `../themes/palettes/<name>.toml` at startup.
- Loads the active curated colorscheme plugin (`solarized-osaka`, `gruvbox`, `tokyonight`, `catppuccin`, `rose-pine`, `kanagawa`, `everforest`, `dracula`, `nord`, `onedark`) or falls back to `zahaan-palette` for pure-palette themes.
- Applies consistent floating window borders, split separators, Diffview/Git, and `IblIndent`/`IblScope` highlights; reloads automatically on `FocusGained` or manually via `:ThemeReload`.

### LSP & Modular Language Packs (`nvim-lspconfig.lua`, `mason.lua`, `treesitter.lua`, `extras/lang/`)
- **Core LSPs** ([`nvim-lspconfig.lua`](lua/zahaan/plugins/nvim-lspconfig.lua)): `ts_ls`, `html`, `cssls`, `angularls`, `lua_ls`, `yamlls` (YAML + Helm templates via `/templates/` or `Chart.yaml`), plus `:LspInfo` and `:LspRestart` commands.
- **Modular Language Packs** ([`plugins/extras/lang/`](lua/zahaan/plugins/extras/lang/)):
  - [`dart.lua`](lua/zahaan/plugins/extras/lang/dart.lua): `dart` Treesitter parser + `dartls` (uses `dart language-server` from your Flutter/Dart SDK).
  - [`go.lua`](lua/zahaan/plugins/extras/lang/go.lua): `go`/`gomod`/`gowork`/`gosum` parsers + Mason `gopls` (`gofumpt`, `staticcheck`, `completeUnimported`, `usePlaceholders`).
  - [`python.lua`](lua/zahaan/plugins/extras/lang/python.lua): `python` parser + Mason `pyright` (`diagnosticMode = "openFilesOnly"`).
  - [`rust.lua`](lua/zahaan/plugins/extras/lang/rust.lua): `rust`/`toml` parsers + system `rust_analyzer` (`/usr/bin/rust-analyzer` with `rust-src`) + `crates.nvim` for `Cargo.toml`.
- **Adding a new language:** Drop a `<lang>.lua` file in `lua/zahaan/plugins/extras/lang/` defining `nvim-treesitter`, `mason-lspconfig.nvim` (optional), and `neovim/nvim-lspconfig` (`opts.servers`). Both `mason.lua` and `treesitter.lua` use `opts_extend = { "ensure_installed" }`.
- **Diagnostic signs:** Sourced from [`core/icons.lua`](lua/zahaan/core/icons.lua) (`Error`, `Warn`, `Hint`, `Info`); inline virtual text is off in favor of `<leader>d` rounded floats.

### Formatting (`none-ls.lua`) & Completion (`nvim-cmp.lua`)
- **Auto-format on save** (`BufWritePre`): runs `prettierd` (excluding `markdown`, `md`, `yaml` so `yamlls` handles YAML/Helm) and `stylua`.
- **Completion (`nvim-cmp`):** Sources `nvim_lsp`, `luasnip` (`friendly-snippets`), `buffer`, `path`, with icons from [`core/icons.lua`](lua/zahaan/core/icons.lua) (`icons.kinds` and `icons.misc.dots`) and rounded borders.

### UI, Navigation & Editing
- **Statusline & Tabline:** `lualine.lua` (global minimal statusline showing unsaved indicator + filename) + `bufferline.lua` (`tabs` mode) + `filename.lua` (`incline.nvim` floating filename badge).
- **Cmdline & Notifications (`noice.lua`):** Centered rounded `cmdline_popup`, rounded hover docs, and `nvim-notify` toasts using `icons.diagnostics`.
- **Indent Guides (`indent.lua`):** `indent-blankline.nvim` (`ibl`) renders `│` indent lines and highlights the active Treesitter scope start and end (`IblIndent` / `IblScope` synced in `theme.lua`).
- **Markdown (`nleaf.lua`):** Edits Markdown as raw text in Neovim and previews it live in the external `leaf` TUI (`<leader>mp`, `<leader>mi`).
- **Commenting & Pairs:** `Comment.nvim` (JSX/TSX-aware via `nvim-ts-context-commentstring`) and `nvim-autopairs` (Treesitter + `nvim-cmp` aware).
- **Navigation (`editor.lua`, `telescope.lua`):** `flash.nvim` (`s` jump) and `telescope.nvim` (`fzf-native` + `file-browser`).
- **Terminal (`terminal.lua`):** `toggleterm.nvim` with persistent horizontal, floating (rounded), and vertical terminals.
- **File Explorer (`nvim-tree.lua`):** Configured with `icons.diagnostics` and natural sorting, currently `enabled = false` in favor of Telescope (`sf`); set `enabled = true` in `plugins/nvim-tree.lua` to use it.

### Git Workflow (`editor.lua`, `ui.lua`)
- **`diffview.nvim`:** Side-by-side before/after (`HEAD` vs working tree) diff view with a left changed-files tree (`listing_style = "tree"`) and live `<Up>`/`<Down>` preview.
- **`Snacks.lazygit`:** Launches Lazygit inside a rounded float with `os.editPreset = "nvim-remote"` (pressing `e` opens the file in the current Neovim instance).
- **`git.nvim`:** Inline blame (`<leader>gb`) and browser link (`<leader>go`).

---

## Keybindings (`core/keymaps.lua`)

All general and plugin keymaps are defined in [`lua/zahaan/core/keymaps.lua`](lua/zahaan/core/keymaps.lua) as a single source of truth.

### General & Editing
| Key | Mode | Action |
|---|---|---|
| `<Esc>` / `q` | Normal | Clear search highlights (`:nohlsearch`) |
| `<C-s>` | Normal / Insert / Visual | Save file |
| `<leader>l` | Normal | Open `:Lazy` plugin manager |
| `<leader>cm` | Normal | Open `:Mason` installer |
| `<leader>un` / `<leader>uh` | Normal | Dismiss notifications / notification history |
| `x` / `dw` | Normal | Delete char / word backwards without yanking |
| `+` / `-` | Normal | Increment / decrement number |
| `<C-a>` | Normal | Select entire file |
| `<s><s>` | Normal | Alias for `sf` (Telescope file browser) |

### Tabs, Buffers & Splits
| Key | Action |
|---|---|
| `te` / `<Tab>` / `<S-Tab>` | New tab / next tab / previous tab |
| `<leader>bd` / `bn` / `bp` / `bb` / `ba` | Delete / next / previous / last / delete all buffers |
| `ss` / `sv` | Horizontal / vertical split |
| `sh` / `sj` / `sk` / `sl` | Move focus left / down / up / right |
| `<C-w>` + Arrow keys | Resize split |

### LSP (on `LspAttach`) & Completion (Insert mode)
| Key | Context | Action |
|---|---|---|
| `K` | Normal (LSP) | Hover documentation (rounded float) |
| `gd` | Normal (LSP) | Go to definition |
| `gf` | Normal / Visual (LSP) | Code actions |
| `<leader>rn` | Normal (LSP) | Rename symbol |
| `<leader>d` | Normal (LSP) | Line diagnostics float |
| `<C-j>` / `<C-k>` | Insert (`nvim-cmp`) | Next / previous completion item |
| `<Tab>` / `<S-Tab>` | Insert / Select (`nvim-cmp`) | Next item or expand/jump snippet / previous |
| `<C-Space>` / `<C-e>` / `<CR>` | Insert (`nvim-cmp`) | Trigger / abort / confirm completion |
| `<C-b>` / `<C-f>` | Insert (`nvim-cmp`) | Scroll completion docs |

### Telescope & Terminal
| Key | Action |
|---|---|
| `sf` / `<leader>fP` | Telescope file browser (current dir) / find plugin files |
| `;f` / `;r` / `;b` / `;t` / `;;` / `;e` / `;s` | Find files / live grep / buffers / help / resume / diagnostics / Treesitter symbols |
| `<C-/>` or `<C-_>` | Toggle terminal |
| `<leader>th` / `<leader>tf` / `<leader>tv` | Horizontal / float / vertical terminal |
| `<Esc><Esc>` | Exit terminal mode |
| `<leader>mp` / `<leader>mi` | Open Leaf Markdown preview / open image under cursor |

### Git (`diffview.nvim`, `Snacks.lazygit`, `git.nvim`)
| Key | Action |
|---|---|
| `<leader>gd` | Toggle Diffview side-by-side diff (`<Up>`/`<Down>` live preview, `q` close) |
| `<leader>gh` / `<leader>gH` | Diffview file history / repo history |
| `<leader>gg` / `<leader>gl` / `<leader>gf` | Open Lazygit / Lazygit repo log / Lazygit file history |
| `<leader>gb` / `<leader>go` | Git blame line / open in browser |
