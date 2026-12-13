-- lua/zahaan/plugins/ui.lua

return {
	{
		"folke/snacks.nvim",
		lazy = false,
		keys = require("zahaan.core.keymaps").lazygit,
		opts = {
			dashboard = {
				preset = {
					header = [[
   ███████╗ █████╗ ██╗  ██╗ █████╗  █████╗ ███╗   ██╗
   ╚══███╔╝██╔══██╗██║  ██║██╔══██╗██╔══██╗████╗  ██║
     ███╔╝ ███████║███████║███████║███████║██╔██╗ ██║
    ███╔╝  ██╔══██║██╔══██║██╔══██║██╔══██║██║╚██╗██║
   ███████╗██║  ██║██║  ██║██║  ██║██║  ██║██║ ╚████║
   ╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═══╝
          ]],
				},
			},
			lazygit = {
				configure = true,
				config = {
					os = {
						editPreset = "nvim-remote",
					},
				},
			},
			styles = {
				lazygit = {
					border = "rounded",
				},
			},
		},
	},
}
