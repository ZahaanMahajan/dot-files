return {
	{
		"nvim-treesitter/nvim-treesitter",
		opts = {
			ensure_installed = { "go", "gomod", "gowork", "gosum" },
		},
	},
	{
		"williamboman/mason-lspconfig.nvim",
		opts = {
			ensure_installed = { "gopls" },
		},
	},
	{
		"neovim/nvim-lspconfig",
		opts = {
			servers = {
				gopls = {
					settings = {
						gopls = {
							gofumpt = true,
							completeUnimported = true,
							usePlaceholders = true,
							staticcheck = true,
							analyses = {
								unusedparams = true,
								nilness = true,
							},
						},
					},
				},
			},
		},
	},
}
