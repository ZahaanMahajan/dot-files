return {
	"nvim-treesitter/nvim-treesitter",
	event = { "BufReadPost", "BufNewFile" },
	build = ":TSUpdate",
	enabled = true,
	opts_extend = { "ensure_installed" },
	opts = {
		ensure_installed = {
			"vimdoc",
			"javascript",
			"typescript",
			"lua",
			"ruby",
			"html",
			"tsx",
			"bash",
			"markdown",
			"markdown_inline",
		},
		indent = { enable = true },
		highlight = {
			enable = true,
		},
	},
}
