return {
	{
		"nvim-treesitter/nvim-treesitter",
		opts = {
			ensure_installed = { "rust", "toml" },
		},
	},
	{
		"neovim/nvim-lspconfig",
		opts = {
			servers = {
				rust_analyzer = {
					settings = {
						["rust-analyzer"] = {
							cargo = {
								allFeatures = true,
								buildScripts = { enable = true },
							},
							procMacro = { enable = true },
							check = { command = "clippy" },
						},
					},
				},
			},
		},
	},
	{
		"Saecki/crates.nvim",
		event = { "BufRead Cargo.toml" },
		opts = {
			completion = {
				crates = {
					enabled = true,
				},
			},
			lsp = {
				enabled = true,
				actions = true,
				completion = true,
				hover = true,
			},
		},
	},
}
