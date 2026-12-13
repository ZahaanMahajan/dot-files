-- lua/zahaan/plugins/mason.lua --
return {
	{
		"williamboman/mason.nvim",
		keys = require("zahaan.core.keymaps").mason,
		opts = {
			ui = {
				border = "rounded",
			},
		},
		config = function(_, opts)
			require("mason").setup(opts)
		end,
	},
	{
		"williamboman/mason-lspconfig.nvim",
		dependencies = { "williamboman/mason.nvim" },
		opts_extend = { "ensure_installed" },
		opts = {
			ensure_installed = {
				"angularls",
				"lua_ls",
				"ts_ls",
				"cssls",
				"html",
			},
			automatic_installation = true,
		},
		config = function(_, opts)
			require("mason-lspconfig").setup(opts)
		end,
	},
	{
		"WhoIsSethDaniel/mason-tool-installer.nvim",
		dependencies = { "williamboman/mason.nvim" },
		opts_extend = { "ensure_installed" },
		opts = {
			ensure_installed = {
				"prettier",
				"stylua",
				"eslint_d",
				"prettierd",
			},
		},
		config = function(_, opts)
			require("mason-tool-installer").setup(opts)
		end,
	},
}
