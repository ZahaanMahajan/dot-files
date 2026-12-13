-- lua/zahaan/theme.lua
-- Shared runtime theme loader (reads themes/current.toml + palettes/*.toml directly),
-- color-pinning pass, fallback palette, and live reload.

local M = {}

local function resolve_themes_dir()
	local candidates = {}
	if vim.env.THEMES_DIR and vim.env.THEMES_DIR ~= "" then
		table.insert(candidates, vim.env.THEMES_DIR)
	end
	if vim.env.XDG_CONFIG_HOME and vim.env.XDG_CONFIG_HOME ~= "" then
		table.insert(candidates, vim.env.XDG_CONFIG_HOME .. "/themes")
	end
	local cfg_parent = vim.fn.fnamemodify(vim.fn.resolve(vim.fn.stdpath("config")), ":h")
	table.insert(candidates, cfg_parent .. "/themes")
	if vim.env.HOME and vim.env.HOME ~= "" then
		table.insert(candidates, vim.env.HOME .. "/.config/themes")
	end
	for _, dir in ipairs(candidates) do
		if vim.fn.isdirectory(dir .. "/palettes") == 1 then
			return dir
		end
	end
	return candidates[1]
end

local themes_dir = resolve_themes_dir()
local current_file = themes_dir .. "/current.toml"

local last_current_sec, last_current_nsec = nil, nil
local last_palette_sec, last_palette_nsec = nil, nil
local last_palette_file = nil
local cached_theme = nil

local function trim(s)
	return (s:gsub("^%s+", ""):gsub("%s+$", ""))
end

local function strip_comment(line)
	local in_dq, in_sq, escaped = false, false, false
	for i = 1, #line do
		local ch = line:sub(i, i)
		if escaped then
			escaped = false
		elseif in_dq then
			if ch == "\\" then
				escaped = true
			elseif ch == '"' then
				in_dq = false
			end
		elseif in_sq then
			if ch == "'" then
				in_sq = false
			end
		else
			if ch == '"' then
				in_dq = true
			elseif ch == "'" then
				in_sq = true
			elseif ch == "#" then
				return line:sub(1, i - 1)
			end
		end
	end
	return line
end

local function parse_toml_value(raw)
	raw = trim(raw)
	if raw == "true" then
		return true
	elseif raw == "false" then
		return false
	end
	local dq = raw:match('^"(.*)"$')
	if dq ~= nil then
		return (dq:gsub('\\"', '"'):gsub("\\\\", "\\"))
	end
	local sq = raw:match("^'(.*)'$")
	if sq ~= nil then
		return sq
	end
	local arr_body = raw:match("^%[(.*)%]$")
	if arr_body ~= nil then
		local list = {}
		for item in arr_body:gmatch("[^,]+") do
			local parsed = parse_toml_value(item)
			if parsed ~= nil and parsed ~= "" then
				table.insert(list, parsed)
			end
		end
		return list
	end
	local num = tonumber(raw)
	if num ~= nil then
		return num
	end
	return raw
end

local function parse_simple_toml(path)
	local f = io.open(path, "r")
	if not f then
		return nil
	end
	local root = {}
	local section = nil
	for line in f:lines() do
		local clean = trim(strip_comment(line))
		if clean ~= "" then
			local sec = clean:match("^%[([%w_%.%-]+)%]$")
			if sec then
				root[sec] = root[sec] or {}
				section = root[sec]
			else
				local k, v = clean:match("^([%w_%-]+)%s*=%s*(.+)$")
				if k and v then
					local target = section or root
					target[k] = parse_toml_value(v)
				end
			end
		end
	end
	f:close()
	return root
end

local function stat_mtime(path)
	local stat = vim.uv.fs_stat(path)
	if stat and stat.mtime then
		return stat.mtime.sec, stat.mtime.nsec
	end
	return nil, nil
end

local function fallback_theme()
	return {
		name = "solarized-osaka",
		display_name = "Solarized Osaka",
		variant = "dark",
		transparent = false,
		opacity = 0.95,
		nvim_plugin = "craftzdog/solarized-osaka.nvim",
		nvim_colorscheme = "solarized-osaka",
		colors = {
			bg = "#030f14",
			bg_alt = "#073642",
			bg_highlight = "#0b4656",
			bg_crust = "#010a0d",
			fg = "#839496",
			fg_emphasis = "#93a1a1",
			fg_bright = "#eee8d5",
			fg_muted = "#586e75",
			fg_subtle = "#657b83",
			on_accent = "#030f14",
			cursor = "#2aa198",
			cursor_text = "#030f14",
			selection_bg = "#073642",
			selection_fg = "#93a1a1",
			border = "#586e75",
			border_active = "#268bd2",
			red = "#dc322f",
			orange = "#cb4b16",
			yellow = "#b58900",
			green = "#859900",
			cyan = "#2aa198",
			blue = "#268bd2",
			violet = "#6c71c4",
			magenta = "#d33682",
		},
		ansi = {},
	}
end

function M.get()
	local c_sec, c_nsec = stat_mtime(current_file)
	local state = parse_simple_toml(current_file) or {}
	local theme_name = type(state.theme) == "string" and state.theme ~= "" and state.theme or "solarized-osaka"
	local palette_file = themes_dir .. "/palettes/" .. theme_name .. ".toml"
	local p_sec, p_nsec = stat_mtime(palette_file)

	if
		cached_theme
		and c_sec == last_current_sec
		and c_nsec == last_current_nsec
		and palette_file == last_palette_file
		and p_sec == last_palette_sec
		and p_nsec == last_palette_nsec
	then
		return cached_theme
	end

	local pal = parse_simple_toml(palette_file)
	if not pal or type(pal.colors) ~= "table" then
		return fallback_theme()
	end

	local meta = type(pal.meta) == "table" and pal.meta or {}
	local tools = type(pal.tools) == "table" and pal.tools or {}
	local ansi_tbl = type(pal.ansi) == "table" and pal.ansi or {}

	local ansi = {}
	if type(ansi_tbl.normal) == "table" then
		for i, col in ipairs(ansi_tbl.normal) do
			ansi[i - 1] = col
		end
	end
	if type(ansi_tbl.bright) == "table" then
		for i, col in ipairs(ansi_tbl.bright) do
			ansi[i + 7] = col
		end
	end

	cached_theme = {
		name = meta.name or theme_name,
		display_name = meta.display_name or theme_name,
		variant = meta.variant == "light" and "light" or "dark",
		transparent = state.transparent == true,
		opacity = type(state.opacity) == "number" and state.opacity or 0.95,
		nvim_plugin = tools.nvim_plugin or "",
		nvim_colorscheme = (tools.nvim_colorscheme and tools.nvim_colorscheme ~= "") and tools.nvim_colorscheme or "custom",
		colors = pal.colors,
		ansi = ansi,
	}
	last_current_sec, last_current_nsec = c_sec, c_nsec
	last_palette_file = palette_file
	last_palette_sec, last_palette_nsec = p_sec, p_nsec
	return cached_theme
end

function M.is_plugin(repo)
	return M.get().nvim_plugin == repo
end

function M.apply_float_highlights(t)
	t = t or M.get()
	local c = t.colors
	local float_bg = t.transparent and "NONE" or c.bg_alt
	local hl = vim.api.nvim_set_hl
	hl(0, "NormalFloat", { fg = c.fg, bg = float_bg })
	hl(0, "FloatBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "FloatTitle", { fg = c.cyan, bg = float_bg, bold = true })
	hl(0, "FloatFooter", { fg = c.fg_muted, bg = float_bg })
end

function M.apply_indent_highlights(t)
	t = t or M.get()
	local c = t.colors
	local hl = vim.api.nvim_set_hl
	hl(0, "IblIndent", { fg = c.border, nocombine = true })
	hl(0, "IblScope", { fg = c.cyan, nocombine = true })
end

function M.apply_alignment_highlights(t)
	t = t or M.get()
	local c = t.colors
	local bg = t.transparent and "NONE" or c.bg
	local bg_alt = t.transparent and "NONE" or c.bg_alt
	local float_bg = bg_alt

	local hl = vim.api.nvim_set_hl
	hl(0, "Normal", { fg = c.fg, bg = bg })
	hl(0, "NormalNC", { fg = c.fg, bg = bg })
	hl(0, "SignColumn", { fg = c.fg_muted, bg = bg })
	hl(0, "EndOfBuffer", { fg = c.bg_alt, bg = bg })
	hl(0, "MsgArea", { fg = c.fg, bg = bg })
	hl(0, "WinSeparator", { fg = c.border, bg = bg })
	hl(0, "VertSplit", { link = "WinSeparator" })
	hl(0, "NvimTreeWinSeparator", { link = "WinSeparator" })
	hl(0, "LineNr", { fg = c.fg_muted, bg = bg })
	hl(0, "CursorLineNr", { fg = c.yellow, bg = bg, bold = true })
	hl(0, "CursorLine", { bg = c.bg_alt })
	hl(0, "Visual", { bg = c.selection_bg, fg = c.selection_fg })
	hl(0, "Search", { bg = c.yellow, fg = c.on_accent })
	hl(0, "IncSearch", { bg = c.orange, fg = c.on_accent, bold = true })
	hl(0, "Pmenu", { fg = c.fg, bg = bg_alt })
	hl(0, "PmenuSel", { fg = c.on_accent, bg = c.blue, bold = true })
	hl(0, "StatusLine", { fg = c.fg_bright, bg = c.bg_alt })
	hl(0, "StatusLineNC", { fg = c.fg_muted, bg = bg_alt })
	hl(0, "InclineNormal", { fg = c.on_accent, bg = c.cyan, bold = true })
	hl(0, "InclineNormalNC", { fg = c.fg_muted, bg = c.bg_alt })
	hl(0, "NvimTreeFolderArrowClosed", { fg = c.cyan })
	hl(0, "NvimTreeFolderArrowOpen", { fg = c.cyan })

	hl(0, "TelescopeNormal", { fg = c.fg, bg = float_bg })
	hl(0, "TelescopeBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "TelescopePromptNormal", { fg = c.fg_bright, bg = float_bg })
	hl(0, "TelescopePromptBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "TelescopeResultsNormal", { fg = c.fg, bg = float_bg })
	hl(0, "TelescopeResultsBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "TelescopePreviewNormal", { fg = c.fg, bg = float_bg })
	hl(0, "TelescopePreviewBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "TelescopeTitle", { fg = c.on_accent, bg = c.blue, bold = true })
	hl(0, "TelescopePromptTitle", { fg = c.on_accent, bg = c.cyan, bold = true })
	hl(0, "TelescopeResultsTitle", { fg = c.on_accent, bg = c.blue, bold = true })
	hl(0, "TelescopePreviewTitle", { fg = c.on_accent, bg = c.green, bold = true })
	hl(0, "TelescopeSelection", { fg = c.fg_bright, bg = c.bg_highlight, bold = true })
	hl(0, "TelescopeMatching", { fg = c.yellow, bold = true })

	hl(0, "NoiceCmdlinePopup", { fg = c.fg, bg = float_bg })
	hl(0, "NoiceCmdlinePopupBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "NoiceCmdlinePopupTitle", { fg = c.cyan, bg = float_bg, bold = true })
	hl(0, "NoiceCmdlineIcon", { fg = c.cyan, bg = float_bg })
	hl(0, "NoicePopup", { fg = c.fg, bg = float_bg })
	hl(0, "NoicePopupBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "NoiceConfirm", { fg = c.fg, bg = float_bg })
	hl(0, "NoiceConfirmBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "NoicePopupmenu", { fg = c.fg, bg = float_bg })
	hl(0, "NoicePopupmenuBorder", { fg = c.border_active, bg = float_bg })
	hl(0, "LspInfoBorder", { fg = c.border_active, bg = float_bg })

	M.apply_float_highlights(t)
	M.apply_indent_highlights(t)
end

function M.apply_fallback_highlights(t)
	local c = t.colors
	local bg = t.transparent and "NONE" or c.bg
	local bg_alt = t.transparent and "NONE" or c.bg_alt
	local hl = vim.api.nvim_set_hl

	vim.cmd("highlight clear")
	if vim.fn.exists("syntax_on") == 1 then
		vim.cmd("syntax reset")
	end
	vim.g.colors_name = "zahaan-palette"

	-- Core UI & editor surfaces
	hl(0, "Normal", { fg = c.fg, bg = bg })
	hl(0, "NormalNC", { fg = c.fg, bg = bg })
	hl(0, "SignColumn", { fg = c.fg_muted, bg = bg })
	hl(0, "EndOfBuffer", { fg = c.bg_alt, bg = bg })
	hl(0, "CursorLine", { bg = c.bg_alt })
	hl(0, "CursorColumn", { bg = c.bg_alt })
	hl(0, "ColorColumn", { bg = c.bg_alt })
	hl(0, "LineNr", { fg = c.fg_muted, bg = bg })
	hl(0, "CursorLineNr", { fg = c.yellow, bg = bg, bold = true })
	hl(0, "Folded", { fg = c.fg_subtle, bg = bg_alt, italic = true })
	hl(0, "FoldColumn", { fg = c.fg_muted, bg = bg })
	hl(0, "Visual", { fg = c.selection_fg, bg = c.selection_bg })
	hl(0, "Search", { fg = c.on_accent, bg = c.yellow })
	hl(0, "IncSearch", { fg = c.on_accent, bg = c.orange, bold = true })
	hl(0, "CurSearch", { fg = c.on_accent, bg = c.orange, bold = true })
	hl(0, "MatchParen", { fg = c.yellow, bg = c.bg_highlight, bold = true })
	hl(0, "WinSeparator", { fg = c.border, bg = bg })
	hl(0, "Directory", { fg = c.blue, bold = true })
	hl(0, "Title", { fg = c.cyan, bold = true })
	hl(0, "Question", { fg = c.green, bold = true })
	hl(0, "MoreMsg", { fg = c.cyan })
	hl(0, "ErrorMsg", { fg = c.red, bold = true })
	hl(0, "WarningMsg", { fg = c.yellow, bold = true })
	hl(0, "NonText", { fg = c.fg_muted })
	hl(0, "SpecialKey", { fg = c.fg_muted })
	hl(0, "Whitespace", { fg = c.bg_highlight })

	-- Popup & tabline
	hl(0, "Pmenu", { fg = c.fg, bg = bg_alt })
	hl(0, "PmenuSel", { fg = c.on_accent, bg = c.blue, bold = true })
	hl(0, "PmenuSbar", { bg = c.bg_alt })
	hl(0, "PmenuThumb", { bg = c.border_active })
	hl(0, "TabLine", { fg = c.fg_muted, bg = c.bg_crust })
	hl(0, "TabLineFill", { bg = c.bg_crust })
	hl(0, "TabLineSel", { fg = c.on_accent, bg = c.blue, bold = true })

	-- Diffs
	hl(0, "DiffAdd", { fg = c.green, bg = c.bg_alt })
	hl(0, "DiffChange", { fg = c.blue, bg = c.bg_alt })
	hl(0, "DiffDelete", { fg = c.red, bg = c.bg_alt })
	hl(0, "DiffText", { fg = c.yellow, bg = c.bg_highlight, bold = true })

	-- Standard Vim syntax
	hl(0, "Comment", { fg = c.fg_muted, italic = true })
	hl(0, "Constant", { fg = c.orange })
	hl(0, "String", { fg = c.green })
	hl(0, "Character", { fg = c.green })
	hl(0, "Number", { fg = c.orange })
	hl(0, "Boolean", { fg = c.orange, bold = true })
	hl(0, "Float", { fg = c.orange })
	hl(0, "Identifier", { fg = c.fg_emphasis })
	hl(0, "Function", { fg = c.blue, bold = true })
	hl(0, "Statement", { fg = c.magenta })
	hl(0, "Conditional", { fg = c.magenta })
	hl(0, "Repeat", { fg = c.magenta })
	hl(0, "Label", { fg = c.cyan })
	hl(0, "Operator", { fg = c.cyan })
	hl(0, "Keyword", { fg = c.violet })
	hl(0, "Exception", { fg = c.red })
	hl(0, "PreProc", { fg = c.orange })
	hl(0, "Include", { fg = c.violet })
	hl(0, "Define", { fg = c.violet })
	hl(0, "Macro", { fg = c.orange })
	hl(0, "Type", { fg = c.yellow })
	hl(0, "StorageClass", { fg = c.violet })
	hl(0, "Structure", { fg = c.yellow })
	hl(0, "Typedef", { fg = c.yellow })
	hl(0, "Special", { fg = c.cyan })
	hl(0, "Delimiter", { fg = c.fg_subtle })
	hl(0, "Underlined", { fg = c.blue, underline = true })
	hl(0, "Error", { fg = c.red, bold = true })
	hl(0, "Todo", { fg = c.on_accent, bg = c.yellow, bold = true })

	-- Diagnostics & LSP
	hl(0, "DiagnosticError", { fg = c.red })
	hl(0, "DiagnosticWarn", { fg = c.yellow })
	hl(0, "DiagnosticInfo", { fg = c.blue })
	hl(0, "DiagnosticHint", { fg = c.cyan })
	hl(0, "DiagnosticUnderlineError", { sp = c.red, undercurl = true })
	hl(0, "DiagnosticUnderlineWarn", { sp = c.yellow, undercurl = true })
	hl(0, "DiagnosticUnderlineInfo", { sp = c.blue, undercurl = true })
	hl(0, "DiagnosticUnderlineHint", { sp = c.cyan, undercurl = true })
	hl(0, "LspReferenceText", { bg = c.bg_highlight })
	hl(0, "LspReferenceRead", { bg = c.bg_highlight })
	hl(0, "LspReferenceWrite", { bg = c.bg_highlight, bold = true })

	-- Treesitter groups
	hl(0, "@comment", { link = "Comment" })
	hl(0, "@string", { link = "String" })
	hl(0, "@string.escape", { fg = c.cyan })
	hl(0, "@string.regex", { fg = c.orange })
	hl(0, "@number", { link = "Number" })
	hl(0, "@boolean", { link = "Boolean" })
	hl(0, "@float", { link = "Float" })
	hl(0, "@function", { link = "Function" })
	hl(0, "@function.builtin", { fg = c.cyan, bold = true })
	hl(0, "@function.method", { fg = c.blue })
	hl(0, "@constructor", { fg = c.yellow })
	hl(0, "@keyword", { link = "Keyword" })
	hl(0, "@keyword.return", { fg = c.magenta, bold = true })
	hl(0, "@keyword.operator", { fg = c.magenta })
	hl(0, "@conditional", { link = "Conditional" })
	hl(0, "@repeat", { link = "Repeat" })
	hl(0, "@operator", { link = "Operator" })
	hl(0, "@type", { link = "Type" })
	hl(0, "@type.builtin", { fg = c.yellow, italic = true })
	hl(0, "@namespace", { fg = c.cyan })
	hl(0, "@module", { fg = c.cyan })
	hl(0, "@constant", { fg = c.orange })
	hl(0, "@constant.builtin", { fg = c.orange, bold = true })
	hl(0, "@variable", { fg = c.fg_emphasis })
	hl(0, "@variable.builtin", { fg = c.red })
	hl(0, "@variable.parameter", { fg = c.fg_bright })
	hl(0, "@property", { fg = c.cyan })
	hl(0, "@field", { fg = c.cyan })
	hl(0, "@punctuation.delimiter", { fg = c.fg_subtle })
	hl(0, "@punctuation.bracket", { fg = c.fg_subtle })
	hl(0, "@tag", { fg = c.blue })
	hl(0, "@tag.attribute", { fg = c.yellow })
	hl(0, "@tag.delimiter", { fg = c.fg_muted })
	hl(0, "@markup.heading", { fg = c.blue, bold = true })
	hl(0, "@markup.link", { fg = c.cyan, underline = true })
	hl(0, "@markup.raw", { fg = c.green })
	hl(0, "@markup.list", { fg = c.yellow })

	-- Telescope, Cmp, Noice, Notify, Bufferline, NvimTree, Snacks, RenderMarkdown
	hl(0, "TelescopeNormal", { fg = c.fg, bg = bg_alt })
	hl(0, "TelescopeBorder", { fg = c.border_active, bg = bg_alt })
	hl(0, "TelescopeTitle", { fg = c.on_accent, bg = c.blue, bold = true })
	hl(0, "TelescopeSelection", { fg = c.fg_bright, bg = c.bg_highlight, bold = true })
	hl(0, "TelescopeMatching", { fg = c.yellow, bold = true })

	hl(0, "CmpItemAbbrMatch", { fg = c.blue, bold = true })
	hl(0, "CmpItemAbbrMatchFuzzy", { fg = c.cyan, bold = true })
	hl(0, "CmpItemKindFunction", { fg = c.blue })
	hl(0, "CmpItemKindKeyword", { fg = c.violet })
	hl(0, "CmpItemKindVariable", { fg = c.fg_emphasis })
	hl(0, "CmpItemKindSnippet", { fg = c.green })

	hl(0, "NoiceCmdlinePopup", { fg = c.fg, bg = bg_alt })
	hl(0, "NoiceCmdlinePopupBorder", { fg = c.border_active, bg = bg_alt })
	hl(0, "NoiceCmdlineIcon", { fg = c.cyan })
	hl(0, "NotifyBackground", { bg = c.bg })

	hl(0, "NvimTreeNormal", { fg = c.fg, bg = bg })
	hl(0, "NvimTreeFolderName", { fg = c.blue })
	hl(0, "NvimTreeOpenedFolderName", { fg = c.cyan, bold = true })
	hl(0, "NvimTreeRootFolder", { fg = c.magenta, bold = true })

	hl(0, "SnacksDashboardHeader", { fg = c.cyan, bold = true })
	hl(0, "SnacksDashboardKey", { fg = c.yellow, bold = true })
	hl(0, "SnacksDashboardIcon", { fg = c.blue })
	hl(0, "SnacksDashboardDesc", { fg = c.fg_emphasis })

	hl(0, "RenderMarkdownH1Bg", { fg = c.blue, bg = c.bg_alt, bold = true })
	hl(0, "RenderMarkdownH2Bg", { fg = c.cyan, bg = c.bg_alt, bold = true })
	hl(0, "RenderMarkdownH3Bg", { fg = c.green, bg = c.bg_alt, bold = true })
	hl(0, "RenderMarkdownCode", { bg = c.bg_alt })
end

local function configure_plugin_options(t)
	if t.nvim_plugin == "craftzdog/solarized-osaka.nvim" then
		local ok, mod = pcall(require, "solarized-osaka")
		if ok then
			mod.setup({ transparent = t.transparent })
		end
	elseif t.nvim_plugin == "ellisonleao/gruvbox.nvim" then
		local ok, mod = pcall(require, "gruvbox")
		if ok then
			mod.setup({ transparent_mode = t.transparent, contrast = "hard" })
		end
	elseif t.nvim_plugin == "folke/tokyonight.nvim" then
		local ok, mod = pcall(require, "tokyonight")
		if ok then
			local style = "night"
			if t.nvim_colorscheme == "tokyonight-storm" then
				style = "storm"
			elseif t.nvim_colorscheme == "tokyonight-day" then
				style = "day"
			elseif t.nvim_colorscheme == "tokyonight-moon" then
				style = "moon"
			end
			mod.setup({ style = style, transparent = t.transparent })
		end
	elseif t.nvim_plugin == "catppuccin/nvim" then
		local ok, mod = pcall(require, "catppuccin")
		if ok then
			mod.setup({ transparent_background = t.transparent })
		end
	elseif t.nvim_plugin == "rose-pine/neovim" then
		local ok, mod = pcall(require, "rose-pine")
		if ok then
			local variant = "main"
			if t.nvim_colorscheme == "rose-pine-moon" then
				variant = "moon"
			elseif t.nvim_colorscheme == "rose-pine-dawn" then
				variant = "dawn"
			end
			mod.setup({ variant = variant, styles = { transparency = t.transparent } })
		end
	elseif t.nvim_plugin == "rebelot/kanagawa.nvim" then
		local ok, mod = pcall(require, "kanagawa")
		if ok then
			mod.setup({ transparent = t.transparent })
		end
	elseif t.nvim_plugin == "neanias/everforest-nvim" then
		local ok, mod = pcall(require, "everforest")
		if ok then
			mod.setup({ background = "hard", transparent_background_level = t.transparent and 2 or 0 })
		end
	elseif t.nvim_plugin == "Mofiqul/dracula.nvim" then
		local ok, mod = pcall(require, "dracula")
		if ok then
			mod.setup({ transparent_bg = t.transparent })
		end
	elseif t.nvim_plugin == "shaunsingh/nord.nvim" then
		vim.g.nord_disable_background = t.transparent
	elseif t.nvim_plugin == "navarasu/onedark.nvim" then
		local ok, mod = pcall(require, "onedark")
		if ok then
			mod.setup({ transparent = t.transparent })
		end
	end
end

function M.lualine_theme(t)
	t = t or M.get()
	local c = t.colors
	return {
		normal = {
			a = { bg = c.cyan, fg = c.on_accent, gui = "bold" },
			b = { bg = c.bg_alt, fg = c.fg_bright },
			c = { bg = c.bg_alt, fg = c.fg },
			z = { bg = c.bg_alt, fg = c.fg_bright },
		},
		insert = {
			a = { bg = c.green, fg = c.on_accent, gui = "bold" },
		},
		visual = {
			a = { bg = c.magenta, fg = c.on_accent, gui = "bold" },
		},
		replace = {
			a = { bg = c.red, fg = c.on_accent, gui = "bold" },
		},
		command = {
			a = { bg = c.yellow, fg = c.on_accent, gui = "bold" },
		},
		inactive = {
			a = { bg = c.bg_alt, fg = c.fg_muted },
			b = { bg = c.bg_alt, fg = c.fg_muted },
			c = { bg = c.bg_alt, fg = c.fg_muted },
		},
	}
end

local function refresh_ui_plugins(t)
	local ok_notify, notify = pcall(require, "notify")
	if ok_notify then
		notify.setup({ background_colour = t.colors.bg })
	end
	local ok_lualine, lualine = pcall(require, "lualine")
	if ok_lualine then
		local cfg = lualine.get_config()
		cfg.options = cfg.options or {}
		cfg.options.theme = M.lualine_theme(t)
		lualine.setup(cfg)
	end
end

local function record_mtime()
	last_current_sec, last_current_nsec = stat_mtime(current_file)
	local state = parse_simple_toml(current_file) or {}
	local theme_name = type(state.theme) == "string" and state.theme ~= "" and state.theme or "solarized-osaka"
	last_palette_file = themes_dir .. "/palettes/" .. theme_name .. ".toml"
	last_palette_sec, last_palette_nsec = stat_mtime(last_palette_file)
end

function M.apply()
	cached_theme = nil
	local t = M.get()
	vim.o.background = t.variant or "dark"
	configure_plugin_options(t)

	local loaded = false
	if t.nvim_colorscheme and t.nvim_colorscheme ~= "" and t.nvim_colorscheme ~= "custom" then
		loaded = pcall(vim.cmd.colorscheme, t.nvim_colorscheme)
	end
	if not loaded then
		M.apply_fallback_highlights(t)
	end

	M.apply_alignment_highlights(t)
	refresh_ui_plugins(t)
	record_mtime()
end

function M.setup_live_reload()
	local group = vim.api.nvim_create_augroup("ZahaanTheme", { clear = true })

	vim.api.nvim_create_autocmd("ColorScheme", {
		group = group,
		pattern = "*",
		callback = function()
			M.apply_alignment_highlights(M.get())
		end,
	})

	vim.api.nvim_create_autocmd("FocusGained", {
		group = group,
		callback = function()
			local c_sec, c_nsec = stat_mtime(current_file)
			local state = parse_simple_toml(current_file) or {}
			local theme_name = type(state.theme) == "string" and state.theme ~= "" and state.theme or "solarized-osaka"
			local pal_file = themes_dir .. "/palettes/" .. theme_name .. ".toml"
			local p_sec, p_nsec = stat_mtime(pal_file)
			if
				c_sec ~= last_current_sec
				or c_nsec ~= last_current_nsec
				or pal_file ~= last_palette_file
				or p_sec ~= last_palette_sec
				or p_nsec ~= last_palette_nsec
			then
				M.apply()
			end
		end,
	})

	pcall(vim.api.nvim_create_user_command, "ThemeReload", function()
		M.apply()
	end, { desc = "Reload active theme from themes/current.toml" })
end

return M
