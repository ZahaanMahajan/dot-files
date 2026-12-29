-- lua/zahaan/core/keymaps.lua --
-- Single source of truth for all general and plugin keymaps.
local keymap = vim.keymap
local opts = { noremap = true, silent = true }

local M = {}

-- ============================================================
-- General Keymaps (always active)
-- ============================================================

-- Clear search highlights with Esc or q
keymap.set("n", "<Esc>", "<cmd>nohlsearch<CR>", { silent = true, desc = "Clear search highlight" })
keymap.set("n", "q", "<cmd>nohlsearch<CR>", { silent = true, desc = "Clear search highlight" })

-- Plugin manager
keymap.set("n", "<leader>l", "<cmd>Lazy<CR>", { desc = "Lazy" })

-- Notifications
keymap.set("n", "<leader>un", function()
	require("notify").dismiss({ silent = true, pending = true })
end, { desc = "Dismiss notifications" })
keymap.set("n", "<leader>uh", "<cmd>Notifications<cr>", { desc = "Notification history" })

-- Editing
keymap.set("n", "x", '"_x')
keymap.set("n", "<s><s>", "sf")
keymap.set("n", "+", "<C-a>")
keymap.set("n", "-", "<C-x>")
keymap.set("n", "dw", 'vb"_d')
keymap.set("n", "<C-a>", "gg<S-v>G")
keymap.set({ "n", "i", "v" }, "<C-s>", "<Esc><cmd>w<CR>", { desc = "Save file" })

-- Tabs
keymap.set("n", "te", ":tabedit")
keymap.set("n", "<tab>", ":tabnext<Return>", opts)
keymap.set("n", "<s-tab>", ":tabprev<Return>", opts)

-- Buffers
keymap.set("n", "<leader>bd", "<cmd>bdelete<CR>", { desc = "Delete buffer" })
keymap.set("n", "<leader>bn", "<cmd>bnext<CR>", { desc = "Next buffer" })
keymap.set("n", "<leader>bp", "<cmd>bprevious<CR>", { desc = "Previous buffer" })
keymap.set("n", "<leader>bb", "<cmd>e#<CR>", { desc = "Last buffer" })
keymap.set("n", "<leader>ba", "<cmd>%bdelete<CR>", { desc = "Delete all buffers" })

-- Splits & window navigation
keymap.set("n", "ss", ":split<Return>", opts)
keymap.set("n", "sv", ":vsplit<Return>", opts)
keymap.set("n", "sh", "<C-w>h")
keymap.set("n", "sk", "<C-w>k")
keymap.set("n", "sj", "<C-w>j")
keymap.set("n", "sl", "<C-w>l")

-- Resize window
keymap.set("n", "<C-w><left>", "<C-w><")
keymap.set("n", "<C-w><right>", "<C-w>>")
keymap.set("n", "<C-w><up>", "<C-w>+")
keymap.set("n", "<C-w><down>", "<C-w>-")

-- ============================================================
-- Mason
-- ============================================================
M.mason = {
	{ "<leader>cm", "<cmd>Mason<CR>", desc = "Mason" },
}

-- ============================================================
-- Markdown Preview (nleaf)
-- ============================================================
M.nleaf = {
	{ "<leader>mp", "<cmd>NLeaf<cr>", desc = "Markdown preview (Leaf)" },
	{ "<leader>mi", "<Plug>(NLeafImage)", desc = "Open image under cursor" },
}

-- ============================================================
-- Lazygit (snacks.nvim)
-- ============================================================
local function run_lazygit(fn)
	if vim.fn.executable("lazygit") ~= 1 then
		vim.notify("lazygit is not installed or not on PATH", vim.log.levels.WARN, { title = "Lazygit" })
		return
	end
	fn()
end

M.lazygit = {
	{ "<leader>gg", function() run_lazygit(function() Snacks.lazygit() end) end, desc = "Lazygit" },
	{ "<leader>gl", function() run_lazygit(function() Snacks.lazygit.log() end) end, desc = "Lazygit Log (cwd)" },
	{ "<leader>gf", function() run_lazygit(function() Snacks.lazygit.log_file() end) end, desc = "Lazygit File History" },
}

-- ============================================================
-- Git (git.nvim & diffview.nvim)
-- ============================================================
M.git = {
	blame = "<Leader>gb",
	browse = "<Leader>go",
}

M.diffview = {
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
}

function M.diffview_panel(actions)
	return {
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
	}
end

-- ============================================================
-- Telescope
-- ============================================================
M.telescope = {
	{
		"<leader>fP",
		function()
			require("telescope.builtin").find_files({
				cwd = require("lazy.core.config").options.root,
			})
		end,
		desc = "Find Plugin File",
	},
	{
		"sf",
		function()
			local telescope = require("telescope")
			local function telescope_buffer_dir()
				return vim.fn.expand("%:p:h")
			end
			telescope.extensions.file_browser.file_browser({
				path = "%:p:h",
				cwd = telescope_buffer_dir(),
				respect_gitignore = false,
				hidden = true,
				grouped = true,
				previewer = true,
				initial_mode = "normal",
				layout_strategy = "horizontal",
				layout_config = {
					height = 0.9,
					width = 0.95,
					preview_width = 0.5,
					preview_cutoff = 120,
					prompt_position = "top",
				},
			})
		end,
		desc = "Open File Browser with the path of the current buffer",
	},
	{
		";f",
		function()
			require("telescope.builtin").find_files({ no_ignore = false, hidden = true })
		end,
		desc = "Find files (respects .gitignore)",
	},
	{
		";r",
		function()
			require("telescope.builtin").live_grep({ additional_args = { "--hidden" } })
		end,
		desc = "Live grep (respects .gitignore)",
	},
	{
		";b",
		function()
			require("telescope.builtin").buffers()
			vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes("<Esc>", true, false, true), "n", true)
		end,
		desc = "List open buffers",
	},
	{
		";t",
		function()
			require("telescope.builtin").help_tags()
		end,
		desc = "Help tags",
	},
	{
		";;",
		function()
			require("telescope.builtin").resume()
		end,
		desc = "Resume last picker",
	},
	{
		";e",
		function()
			require("telescope.builtin").diagnostics()
		end,
		desc = "List diagnostics",
	},
	{
		";s",
		function()
			require("telescope.builtin").treesitter()
		end,
		desc = "Treesitter symbols",
	},
}

function M.telescope_file_browser(actions, fb_actions)
	return {
		["n"] = {
			["N"] = fb_actions.create,
			["h"] = fb_actions.goto_parent_dir,
			["/"] = function()
				vim.cmd("startinsert")
			end,
			["<C-u>"] = function(prompt_bufnr)
				for _ = 1, 10 do
					actions.move_selection_previous(prompt_bufnr)
				end
			end,
			["<C-d>"] = function(prompt_bufnr)
				for _ = 1, 10 do
					actions.move_selection_next(prompt_bufnr)
				end
			end,
			["<PageUp>"] = actions.preview_scrolling_up,
			["<PageDown>"] = actions.preview_scrolling_down,
		},
	}
end

-- ============================================================
-- Terminal (toggleterm.nvim)
-- ============================================================
M.terminal_open_mapping = [[<c-/>]]

M.terminal = {
	{ "<C-/>", desc = "Toggle terminal" },
	{ "<C-_>", desc = "Toggle terminal (fallback)" },
	{ "<leader>th", "<cmd>1ToggleTerm direction=horizontal<cr>", desc = "Horizontal terminal" },
	{ "<leader>tf", "<cmd>2ToggleTerm direction=float<cr>", desc = "Float terminal" },
	{ "<leader>tv", "<cmd>3ToggleTerm direction=vertical<cr>", desc = "Vertical terminal" },
}

function M.setup_terminal()
	keymap.set({ "n", "t" }, "<C-_>", "<Cmd>ToggleTerm<CR>", { desc = "Toggle terminal" })
	keymap.set("t", "<esc><esc>", [[<C-\><C-n>]], { desc = "Exit terminal mode" })
	keymap.set("n", "<leader>th", "<cmd>1ToggleTerm direction=horizontal<cr>", { desc = "Horizontal terminal" })
	keymap.set("n", "<leader>tf", "<cmd>2ToggleTerm direction=float<cr>", { desc = "Float terminal" })
	keymap.set("n", "<leader>tv", "<cmd>3ToggleTerm direction=vertical<cr>", { desc = "Vertical terminal" })
end

-- ============================================================
-- File Explorer (nvim-tree.lua)
-- ============================================================
function M.setup_nvim_tree()
	keymap.set("n", "<leader>ee", "<Cmd>NvimTreeToggle<CR>", { desc = "Toggle file explorer" })
	keymap.set("n", "<leader>ef", "<cmd>NvimTreeFindFileToggle<CR>", { desc = "Toggle file explorer on current file" })
	keymap.set("n", "<leader>ec", "<cmd>NvimTreeCollapse<CR>", { desc = "Collapse file explorer" })
	keymap.set("n", "<leader>er", "<cmd>NvimTreeRefresh<CR>", { desc = "Refresh file explorer" })
end

-- ============================================================
-- LSP (buffer-local on LspAttach)
-- ============================================================
function M.setup_lsp(bufnr)
	keymap.set("n", "K", function()
		vim.lsp.buf.hover({ border = "rounded" })
	end, { buffer = bufnr, desc = "Hover docs" })
	keymap.set("n", "<leader>rn", vim.lsp.buf.rename, { buffer = bufnr, desc = "Smart rename" })
	keymap.set({ "n", "v" }, "gf", vim.lsp.buf.code_action, { buffer = bufnr, desc = "Code actions" })
	keymap.set("n", "<leader>d", vim.diagnostic.open_float, { buffer = bufnr, desc = "Line diagnostics" })
	keymap.set("n", "gd", vim.lsp.buf.definition, { buffer = bufnr, desc = "Go to definition" })
end

-- ============================================================
-- Completion (nvim-cmp)
-- ============================================================
function M.cmp_mappings(cmp, luasnip, has_words_before)
	return cmp.mapping.preset.insert({
		["<C-k>"] = cmp.mapping.select_prev_item(),
		["<C-j>"] = cmp.mapping.select_next_item(),
		["<C-b>"] = cmp.mapping.scroll_docs(-4),
		["<C-f>"] = cmp.mapping.scroll_docs(4),
		["<C-Space>"] = cmp.mapping.complete(),
		["<C-e>"] = cmp.mapping.abort(),
		["<CR>"] = cmp.mapping.confirm({ select = false }),
		["<Tab>"] = cmp.mapping(function(fallback)
			if cmp.visible() then
				cmp.select_next_item()
			elseif luasnip.expand_or_jumpable() then
				luasnip.expand_or_jump()
			elseif has_words_before() then
				cmp.complete()
			else
				fallback()
			end
		end, { "i", "s" }),
		["<S-Tab>"] = cmp.mapping(function(fallback)
			if cmp.visible() then
				cmp.select_prev_item()
			elseif luasnip.jumpable(-1) then
				luasnip.jump(-1)
			else
				fallback()
			end
		end, { "i", "s" }),
	})
end

return M
