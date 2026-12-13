return {
	{
		"nvim-treesitter/nvim-treesitter",
		opts = {
			ensure_installed = { "dart" },
		},
	},
	{
		"neovim/nvim-lspconfig",
		opts = {
			servers = {
				dartls = {},
			},
		},
	},
}
