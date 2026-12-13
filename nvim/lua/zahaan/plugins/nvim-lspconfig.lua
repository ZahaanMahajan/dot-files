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
				local bufnr = args.buf
				vim.keymap.set("n", "K", function()
					vim.lsp.buf.hover({ border = "rounded" })
				end, { buffer = bufnr, desc = "Hover docs" })
				vim.keymap.set("n", "<leader>rn", vim.lsp.buf.rename, { buffer = bufnr, desc = "Smart rename" })
				vim.keymap.set({ "n", "v" }, "gf", vim.lsp.buf.code_action, { buffer = bufnr, desc = "Code actions" })
				vim.keymap.set(
					"n",
					"<leader>d",
					vim.diagnostic.open_float,
					{ buffer = bufnr, desc = "Line diagnostics" }
				)
				vim.keymap.set("n", "gd", vim.lsp.buf.definition, { buffer = bufnr, desc = "Go to definition" })
			end,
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
