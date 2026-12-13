-- lua/zahaan/plugins/editor.lua

return {
	-- Flash (quick navigation)
	{
		"folke/flash.nvim",
		enabled = true,
		opts = {
			search = {
				forward = true,
				multi_window = false,
				wrap = false,
				incremental = true,
			},
		},
	},

	-- Git diff view (side-by-side before/after with changed-files tree)
	{
		"sindrets/diffview.nvim",
		dependencies = { "nvim-tree/nvim-web-devicons" },
		cmd = { "DiffviewOpen", "DiffviewClose", "DiffviewToggleFiles", "DiffviewFileHistory" },
		keys = require("zahaan.core.keymaps").diffview,
		config = function()
			local actions = require("diffview.actions")
			local icons = require("zahaan.core.icons")

			require("diffview").setup({
				use_icons = true,
				icons = {
					folder_closed = vim.trim(icons.kinds.Folder),
					folder_open = "",
				},
				signs = {
					fold_closed = vim.trim(icons.kinds.Collapsed),
					fold_open = "",
					done = "✓",
				},
				view = {
					default = {
						layout = "diff2_horizontal",
					},
					file_history = {
						layout = "diff2_horizontal",
					},
				},
				file_panel = {
					listing_style = "tree",
					tree_options = {
						flatten_dirs = true,
						folder_statuses = "only_folded",
					},
					win_config = {
						position = "left",
						width = 35,
					},
				},
				keymaps = require("zahaan.core.keymaps").diffview_panel(actions),
			})
		end,
	},

	-- Git integration
	{
		"dinhhuy258/git.nvim",
		event = "BufReadPre",
		opts = {
			keymaps = require("zahaan.core.keymaps").git,
		},
	},
}
