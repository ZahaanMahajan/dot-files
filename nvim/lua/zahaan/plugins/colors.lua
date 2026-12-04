-- lua/zahaan/plugins/colors.lua --
local function is_active_plugin(repo)
	return function()
		return require("zahaan.theme").is_plugin(repo)
	end
end

return {
	-- Anchor loader runs after any active colorscheme plugin (priority 1001)
	-- and before regular UI/editor plugins (priority 50).
	{
		"craftzdog/solarized-osaka.nvim",
		lazy = false,
		priority = 999,
		config = function()
			local theme = require("zahaan.theme")
			theme.apply()
			theme.setup_live_reload()
		end,
	},
	{
		"ellisonleao/gruvbox.nvim",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("ellisonleao/gruvbox.nvim"),
	},
	{
		"folke/tokyonight.nvim",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("folke/tokyonight.nvim"),
	},
	{
		"catppuccin/nvim",
		name = "catppuccin",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("catppuccin/nvim"),
	},
	{
		"rose-pine/neovim",
		name = "rose-pine",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("rose-pine/neovim"),
	},
}
