-- ╔══════════════════════════════════════════════════╗
-- ║       WezTerm · Dynamic Theme Consumer           ║
-- ╚══════════════════════════════════════════════════╝
local wezterm = require("wezterm")
local config = wezterm.config_builder()

local theme_path = wezterm.config_dir .. "/theme.lua"
if wezterm.add_to_config_reload_watch_list then
	wezterm.add_to_config_reload_watch_list(theme_path)
end
local ok, theme = pcall(dofile, theme_path)

-- ── Font ───────────────────────────────────────────
config.font = wezterm.font_with_fallback({
	{ family = "PlemolJP Console NF", weight = "Regular" },
	{ family = "JetBrainsMono Nerd Font", weight = "Regular" },
	"Noto Color Emoji",
})
config.font_size = 16.0
config.line_height = 1.0

-- ── Window ─────────────────────────────────────────
config.window_background_opacity = (ok and theme.opacity) or 1.0
config.window_padding = { left = 12, right = 12, top = 12, bottom = 4 }
config.window_decorations = "RESIZE"
config.initial_cols = 140
config.initial_rows = 38

-- ── Tab bar ────────────────────────────────────────
config.hide_tab_bar_if_only_one_tab = true
config.use_fancy_tab_bar = false
config.tab_bar_at_bottom = true

-- ── Theme Colors (generated from ~/.config/themes/) ──
if ok and theme.colors then
	config.colors = theme.colors
end

-- ── Cursor ─────────────────────────────────────────
config.default_cursor_style = "BlinkingBar"
config.cursor_blink_rate = 500
config.cursor_blink_ease_in = "Constant"
config.cursor_blink_ease_out = "Constant"

-- ── Scroll ─────────────────────────────────────────
config.scrollback_lines = 10000
config.enable_scroll_bar = false

-- ── Keys ───────────────────────────────────────────
config.keys = {
	{ key = "d", mods = "CTRL|SHIFT", action = wezterm.action.SplitHorizontal({ domain = "CurrentPaneDomain" }) },
	{ key = "e", mods = "CTRL|SHIFT", action = wezterm.action.SplitVertical({ domain = "CurrentPaneDomain" }) },
	{ key = "=", mods = "CTRL", action = wezterm.action.IncreaseFontSize },
	{ key = "-", mods = "CTRL", action = wezterm.action.DecreaseFontSize },
	{ key = "0", mods = "CTRL", action = wezterm.action.ResetFontSize },
}

-- ── Misc ───────────────────────────────────────────
config.audible_bell = "Disabled"
config.check_for_updates = false

return config
