-- Telescope
return {
	"nvim-telescope/telescope.nvim",
	dependencies = {
		{ "nvim-telescope/telescope-fzf-native.nvim", build = "make" },
		"nvim-telescope/telescope-file-browser.nvim",
	},
	keys = require("zahaan.core.keymaps").telescope,
	config = function(_, opts)
		local telescope = require("telescope")
		local actions = require("telescope.actions")
		local fb_actions = telescope.extensions.file_browser.actions

		opts.defaults = vim.tbl_deep_extend("force", opts.defaults or {}, {
			wrap_results = true,
			layout_strategy = "horizontal",
			layout_config = { prompt_position = "top" },
			sorting_strategy = "ascending",
			winblend = 0,
			mappings = { n = {} },
		})

		opts.pickers = {
			diagnostics = {
				theme = "ivy",
				initial_mode = "normal",
				layout_config = { preview_cutoff = 9999 },
			},
		}

		opts.extensions = {
			file_browser = {
				theme = "dropdown",
				hijack_netrw = true,
				mappings = require("zahaan.core.keymaps").telescope_file_browser(actions, fb_actions),
			},
		}

		telescope.setup(opts)
		telescope.load_extension("fzf")
		telescope.load_extension("file_browser")
	end,
}
