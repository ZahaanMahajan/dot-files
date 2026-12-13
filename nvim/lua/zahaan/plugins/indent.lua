-- lua/zahaan/plugins/indent.lua --
return {
	"lukas-reineke/indent-blankline.nvim",
	main = "ibl",
	event = { "BufReadPost", "BufNewFile" },
	opts = {
		indent = {
			char = "│",
			tab_char = "│",
		},
		scope = {
			enabled = true,
			show_start = true,
			show_end = true,
			highlight = { "IblScope" },
		},
		exclude = {
			filetypes = {
				"help",
				"lazy",
				"mason",
				"notify",
				"snacks_dashboard",
				"toggleterm",
				"NvimTree",
			},
		},
	},
	config = function(_, opts)
		local hooks = require("ibl.hooks")
		hooks.register(hooks.type.HIGHLIGHT_SETUP, function()
			require("zahaan.theme").apply_indent_highlights()
		end)
		require("ibl").setup(opts)
	end,
}
