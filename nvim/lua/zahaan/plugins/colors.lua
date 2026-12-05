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
	{
		"rebelot/kanagawa.nvim",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("rebelot/kanagawa.nvim"),
	},
	{
		"neanias/everforest-nvim",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("neanias/everforest-nvim"),
	},
	{
		"Mofiqul/dracula.nvim",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("Mofiqul/dracula.nvim"),
	},
	{
		"shaunsingh/nord.nvim",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("shaunsingh/nord.nvim"),
	},
	{
		"navarasu/onedark.nvim",
		lazy = false,
		priority = 1001,
		enabled = is_active_plugin("navarasu/onedark.nvim"),
	},
}
