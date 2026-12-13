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
		keys = {
			{
				"<leader>gd",
				function()
					local lib = require("diffview.lib")
					if next(lib.views) == nil then
						vim.cmd("DiffviewOpen")
					else
						vim.cmd("DiffviewClose")
					end
				end,
				desc = "Toggle Git diff view",
			},
			{ "<leader>gh", "<cmd>DiffviewFileHistory %<CR>", desc = "Git file history" },
			{ "<leader>gH", "<cmd>DiffviewFileHistory<CR>", desc = "Git repo history" },
		},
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
				keymaps = {
					view = {
						{ "n", "q", "<cmd>DiffviewClose<CR>", { desc = "Close diff view" } },
					},
					file_panel = {
						{ "n", "<Down>", actions.select_next_entry, { desc = "Preview next changed file" } },
						{ "n", "<Up>", actions.select_prev_entry, { desc = "Preview previous changed file" } },
						{ "n", "j", actions.select_next_entry, { desc = "Preview next changed file" } },
						{ "n", "k", actions.select_prev_entry, { desc = "Preview previous changed file" } },
						{ "n", "q", "<cmd>DiffviewClose<CR>", { desc = "Close diff view" } },
					},
					file_history_panel = {
						{ "n", "<Down>", actions.select_next_entry, { desc = "Preview next commit" } },
						{ "n", "<Up>", actions.select_prev_entry, { desc = "Preview previous commit" } },
						{ "n", "j", actions.select_next_entry, { desc = "Preview next commit" } },
						{ "n", "k", actions.select_prev_entry, { desc = "Preview previous commit" } },
						{ "n", "q", "<cmd>DiffviewClose<CR>", { desc = "Close diff view" } },
					},
				},
			})
		end,
	},

	-- Git integration
	{
		"dinhhuy258/git.nvim",
		event = "BufReadPre",
		opts = {
			keymaps = {
				blame = "<Leader>gb",
				browse = "<Leader>go",
			},
		},
	},
}
