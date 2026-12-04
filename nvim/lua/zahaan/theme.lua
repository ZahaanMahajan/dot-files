-- lua/zahaan/theme.lua
-- Shared runtime theme loader, color-pinning pass, fallback palette, and live reload.

local M = {}

local theme_file = vim.fn.stdpath("config") .. "/lua/zahaan/theme_current.lua"
local last_mtime_sec = nil
local last_mtime_nsec = nil

function M.get()
	package.loaded["zahaan.theme_current"] = nil
	local ok, data = pcall(require, "zahaan.theme_current")
	if ok and type(data) == "table" then
		return data
	end
	-- Safe fallback before themes/apply.py runs for the first time
	return {
		name = "solarized-osaka",
		variant = "dark",
		transparent = false,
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
	}
end

function M.is_plugin(repo)
	return M.get().nvim_plugin == repo
end

function M.apply_float_highlights(t)
	t = t or M.get()
	local c = t.colors
	local float_bg = t.transparent and "NONE" or c.bg_alt
	vim.api.nvim_set_hl(0, "NormalFloat", { fg = c.fg, bg = float_bg })
	vim.api.nvim_set_hl(0, "FloatBorder", { fg = c.border_active, bg = float_bg })
	vim.api.nvim_set_hl(0, "FloatTitle", { fg = c.cyan, bg = float_bg, bold = true })
end

function M.apply_alignment_highlights(t)
	t = t or M.get()
	local c = t.colors
	local bg = t.transparent and "NONE" or c.bg
	local bg_alt = t.transparent and "NONE" or c.bg_alt

	local hl = vim.api.nvim_set_hl
	hl(0, "Normal", { fg = c.fg, bg = bg })
	hl(0, "NormalNC", { fg = c.fg, bg = bg })
	hl(0, "SignColumn", { fg = c.fg_muted, bg = bg })
	hl(0, "EndOfBuffer", { fg = c.bg_alt, bg = bg })
	hl(0, "MsgArea", { fg = c.fg, bg = bg })
	hl(0, "WinSeparator", { fg = c.border, bg = bg })
	hl(0, "LineNr", { fg = c.fg_muted, bg = bg })
	hl(0, "CursorLineNr", { fg = c.yellow, bg = bg, bold = true })
	hl(0, "CursorLine", { bg = c.bg_alt })
	hl(0, "Visual", { bg = c.selection_bg, fg = c.selection_fg })
	hl(0, "Search", { bg = c.yellow, fg = c.on_accent })
	hl(0, "IncSearch", { bg = c.orange, fg = c.on_accent, bold = true })
	hl(0, "Pmenu", { fg = c.fg, bg = bg_alt })
	hl(0, "PmenuSel", { fg = c.on_accent, bg = c.blue, bold = true })
	hl(0, "StatusLine", { fg = c.fg_bright, bg = c.bg_alt })
	hl(0, "StatusLineNC", { fg = c.fg_muted, bg = bg })
	hl(0, "InclineNormal", { fg = c.on_accent, bg = c.cyan, bold = true })
	hl(0, "InclineNormalNC", { fg = c.fg_muted, bg = c.bg_alt })
	hl(0, "NvimTreeFolderArrowClosed", { fg = c.cyan })
	hl(0, "NvimTreeFolderArrowOpen", { fg = c.cyan })

	M.apply_float_highlights(t)
end

function M.apply_fallback_highlights(t)
	local c = t.colors
	local bg = t.transparent and "NONE" or c.bg
	local hl = vim.api.nvim_set_hl

	vim.cmd("highlight clear")
	if vim.fn.exists("syntax_on") == 1 then
		vim.cmd("syntax reset")
	end
	vim.g.colors_name = "zahaan-fallback"

	hl(0, "Normal", { fg = c.fg, bg = bg })
	hl(0, "Comment", { fg = c.fg_muted, italic = true })
	hl(0, "Constant", { fg = c.cyan })
	hl(0, "String", { fg = c.green })
	hl(0, "Character", { fg = c.green })
	hl(0, "Number", { fg = c.orange })
	hl(0, "Boolean", { fg = c.orange })
	hl(0, "Identifier", { fg = c.blue })
	hl(0, "Function", { fg = c.blue, bold = true })
	hl(0, "Statement", { fg = c.magenta })
	hl(0, "Conditional", { fg = c.magenta })
	hl(0, "Repeat", { fg = c.magenta })
	hl(0, "Operator", { fg = c.fg_emphasis })
	hl(0, "Keyword", { fg = c.violet })
	hl(0, "PreProc", { fg = c.orange })
	hl(0, "Type", { fg = c.yellow })
	hl(0, "Special", { fg = c.cyan })
	hl(0, "Error", { fg = c.red, bold = true })
	hl(0, "Todo", { fg = c.on_accent, bg = c.yellow, bold = true })

	hl(0, "DiagnosticError", { fg = c.red })
	hl(0, "DiagnosticWarn", { fg = c.yellow })
	hl(0, "DiagnosticInfo", { fg = c.blue })
	hl(0, "DiagnosticHint", { fg = c.cyan })

	hl(0, "@comment", { link = "Comment" })
	hl(0, "@string", { link = "String" })
	hl(0, "@number", { link = "Number" })
	hl(0, "@function", { link = "Function" })
	hl(0, "@keyword", { link = "Keyword" })
	hl(0, "@type", { link = "Type" })
	hl(0, "@variable", { fg = c.fg_emphasis })
	hl(0, "@property", { fg = c.cyan })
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
			mod.setup({ style = "night", transparent = t.transparent })
		end
	elseif t.nvim_plugin == "catppuccin/nvim" then
		local ok, mod = pcall(require, "catppuccin")
		if ok then
			mod.setup({ transparent_background = t.transparent })
		end
	elseif t.nvim_plugin == "rose-pine/neovim" then
		local ok, mod = pcall(require, "rose-pine")
		if ok then
			mod.setup({ styles = { transparency = t.transparent } })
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
			a = { bg = c.bg, fg = c.fg_muted },
			b = { bg = c.bg, fg = c.fg_muted },
			c = { bg = c.bg, fg = c.fg_muted },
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
	local stat = vim.uv.fs_stat(theme_file)
	if stat and stat.mtime then
		last_mtime_sec = stat.mtime.sec
		last_mtime_nsec = stat.mtime.nsec
	end
end

function M.apply()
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
			local stat = vim.uv.fs_stat(theme_file)
			if not stat or not stat.mtime then
				return
			end
			if stat.mtime.sec ~= last_mtime_sec or stat.mtime.nsec ~= last_mtime_nsec then
				M.apply()
			end
		end,
	})

	pcall(vim.api.nvim_create_user_command, "ThemeReload", function()
		M.apply()
	end, { desc = "Reload active theme from zahaan.theme_current" })
end

return M
