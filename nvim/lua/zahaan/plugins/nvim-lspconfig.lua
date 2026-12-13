return {
	"neovim/nvim-lspconfig",
	event = { "BufReadPre", "BufNewFile" },
	dependencies = {
		"hrsh7th/cmp-nvim-lsp",
	},
	enabled = true,
	config = function(_, opts)
		local cmp_nvim_lsp = require("cmp_nvim_lsp")
		local capabilities = cmp_nvim_lsp.default_capabilities()
		local icons = require("zahaan.core.icons")

		-- Add Helm filetype detection so template files are treated right
		vim.filetype.add({
			extension = {
				yaml = function(path, _)
					if path:match("/templates/") or path:match("Chart.yaml") then
						return "helm"
					end
					return "yaml"
				end,
			},
		})

		-- Diagnostics config
		vim.diagnostic.config({
			virtual_text = false,
			float = { border = "rounded" },
			signs = {
				text = {
					[vim.diagnostic.severity.ERROR] = icons.diagnostics.Error,
					[vim.diagnostic.severity.WARN] = icons.diagnostics.Warn,
					[vim.diagnostic.severity.HINT] = icons.diagnostics.Hint,
					[vim.diagnostic.severity.INFO] = icons.diagnostics.Info,
				},
			},
		})

		-- Float window theme alignment
		pcall(function()
			require("lspconfig.ui.windows").default_options.border = "rounded"
		end)
		local set_hl_for_floating_window = function()
			require("zahaan.theme").apply_float_highlights()
		end
		set_hl_for_floating_window()
		vim.api.nvim_create_autocmd("ColorScheme", {
			pattern = "*",
			callback = set_hl_for_floating_window,
		})

		-- Keymaps on LSP attach
		vim.api.nvim_create_autocmd("LspAttach", {
			callback = function(args)
				require("zahaan.core.keymaps").setup_lsp(args.buf)
			end,
		})

		-- Convenience aliases for Neovim 0.12's :checkhealth vim.lsp and :lsp restart
		pcall(vim.api.nvim_create_user_command, "LspInfo", function()
			vim.cmd("checkhealth vim.lsp")
		end, { desc = "Show active and configured LSP clients" })

		pcall(vim.api.nvim_create_user_command, "LspRestart", function(cmd_opts)
			if cmd_opts.args ~= "" then
				vim.cmd("lsp restart " .. cmd_opts.args)
			else
				vim.cmd("lsp restart")
			end
		end, {
			nargs = "?",
			complete = function()
				return vim.tbl_map(function(c)
					return c.name
				end, vim.lsp.get_clients())
			end,
			desc = "Restart active LSP clients",
		})

		-- Server configs using new vim.lsp.config API
		local servers = vim.tbl_deep_extend("force", {
			yamlls = {
				filetypes = { "yaml", "helm" },
				settings = {
					yaml = {
						format = { enable = true, bracketSpacing = false },
					},
				},
			},
			ts_ls = {},
			html = {},
			angularls = {
				root_markers = { "angular.json", "project.json", "nx.json" },
			},
			cssls = {},
			lua_ls = {
				settings = {
					Lua = {
						diagnostics = { globals = { "vim" } },
						workspace = {
							library = {
								[vim.fn.expand("$VIMRUNTIME/lua")] = true,
								[vim.fn.stdpath("config") .. "/lua"] = true,
							},
						},
					},
				},
			},
		}, (opts and opts.servers) or {})

		local setup = (opts and opts.setup) or {}
		for server, config in pairs(servers) do
			if config ~= false then
				local server_config = vim.tbl_deep_extend("force", {
					capabilities = capabilities,
				}, type(config) == "table" and config or {})
				if not (setup[server] and setup[server](server, server_config)) then
					vim.lsp.config(server, server_config)
					vim.lsp.enable(server)
				end
			end
		end
	end,
}
