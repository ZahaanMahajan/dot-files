return {
	"akinsho/toggleterm.nvim",
	version = "*",
	cmd = { "ToggleTerm", "TermExec" },
	keys = require("zahaan.core.keymaps").terminal,
	opts = {
		size = function(term)
			if term.direction == "horizontal" then
				return 15
			elseif term.direction == "vertical" then
				return vim.o.columns * 0.4
			end
		end,
		open_mapping = require("zahaan.core.keymaps").terminal_open_mapping, -- the main toggle key
		shade_terminals = true, -- slightly darker bg for terminal windows
		start_in_insert = true, -- already typing when terminal opens
		insert_mappings = true, -- open_mapping works in insert mode too
		terminal_mappings = true, -- and inside the terminal itself
		persist_size = true,
		persist_mode = true,
		direction = "horizontal", -- bottom split by default
		close_on_exit = true, -- auto-close when shell exits
		shell = vim.o.shell,
		float_opts = {
			border = "rounded",
		},
	},
	config = function(_, opts)
		require("toggleterm").setup(opts)
		require("zahaan.core.keymaps").setup_terminal()
	end,
}
