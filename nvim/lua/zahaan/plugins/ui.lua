-- lua/zahaan/plugins/ui.lua

local function run_lazygit(fn)
	if vim.fn.executable("lazygit") ~= 1 then
		vim.notify("lazygit is not installed or not on PATH", vim.log.levels.WARN, { title = "Lazygit" })
		return
	end
	fn()
end

return {
	{
		"folke/snacks.nvim",
		lazy = false,
		keys = {
			{ "<leader>gg", function() run_lazygit(function() Snacks.lazygit() end) end, desc = "Lazygit" },
			{ "<leader>gl", function() run_lazygit(function() Snacks.lazygit.log() end) end, desc = "Lazygit Log (cwd)" },
			{ "<leader>gf", function() run_lazygit(function() Snacks.lazygit.log_file() end) end, desc = "Lazygit File History" },
		},
		opts = {
			dashboard = {
				preset = {
					header = [[
   ███████╗ █████╗ ██╗  ██╗ █████╗  █████╗ ███╗   ██╗
   ╚══███╔╝██╔══██╗██║  ██║██╔══██╗██╔══██╗████╗  ██║
     ███╔╝ ███████║███████║███████║███████║██╔██╗ ██║
    ███╔╝  ██╔══██║██╔══██║██╔══██║██╔══██║██║╚██╗██║
   ███████╗██║  ██║██║  ██║██║  ██║██║  ██║██║ ╚████║
   ╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═══╝
          ]],
				},
			},
			lazygit = {
				configure = true,
				config = {
					os = {
						editPreset = "nvim-remote",
					},
				},
			},
			styles = {
				lazygit = {
					border = "rounded",
				},
			},
		},
	},
}
