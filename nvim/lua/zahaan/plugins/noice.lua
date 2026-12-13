-- Noice (Command Line + LSP UI)
return {
	"folke/noice.nvim",
	event = "VeryLazy",
	dependencies = {
		"MunifTanjim/nui.nvim",
		{
			"rcarriga/nvim-notify",
			opts = function()
				local icons = require("zahaan.core.icons")
				return {
					background_colour = require("zahaan.theme").get().colors.bg,
					icons = {
						ERROR = vim.trim(icons.diagnostics.Error),
						WARN = vim.trim(icons.diagnostics.Warn),
						INFO = vim.trim(icons.diagnostics.Info),
					},
				}
			end,
		},
	},
	opts = {
		-- ----- Presets -----
		presets = {
			lsp_doc_border = true,
		},
		-- ----- Cmdline (the : popup) -----
		cmdline = {
			view = "cmdline_popup",
		},
		-- ----- View definitions -----
		views = {
			cmdline_popup = {
				position = { row = "20%", col = "50%" },
				size = { width = 70, height = "auto" },
				border = { style = "rounded" },
				win_options = {
					winhighlight = { Normal = "NoiceCmdlinePopup", FloatBorder = "NoiceCmdlinePopupBorder" },
				},
			},
			popupmenu = {
				border = { style = "rounded", padding = { 0, 1 } },
				win_options = {
					winhighlight = { Normal = "NoicePopupmenu", FloatBorder = "NoicePopupmenuBorder" },
				},
			},
			popup = {
				border = { style = "rounded" },
				win_options = {
					winhighlight = { Normal = "NoicePopup", FloatBorder = "NoicePopupBorder" },
				},
			},
			confirm = {
				border = { style = "rounded" },
				win_options = {
					winhighlight = { Normal = "NoiceConfirm", FloatBorder = "NoiceConfirmBorder" },
				},
			},
			hover = {
				border = { style = "rounded" },
				size = { max_width = 80, max_height = 20 },
				win_options = {
					winhighlight = { Normal = "NormalFloat", FloatBorder = "FloatBorder" },
				},
			},
		},
		-- ----- Routes (suppress noisy messages) -----
		routes = {
			{
				filter = {
					event = "notify",
					find = "No information available",
				},
				opts = { skip = true },
			},
		},
	},
}
