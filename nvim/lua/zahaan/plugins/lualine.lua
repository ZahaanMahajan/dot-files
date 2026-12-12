-- lua/zahaan/plugins/lualine-nvim.lua --

return {
	"nvim-lualine/lualine.nvim",
	config = function()
		local theme_mod = require("zahaan.theme")

		local function modified_text()
			if vim.bo.modified then
				return "✘"
			end
			return " "
		end

		require("lualine").setup({
			options = {
				theme = theme_mod.lualine_theme(),
				globalstatus = true,
			},
			sections = {
				lualine_a = {
					{
						modified_text,
						separator = { right = "" },
						padding = {
							left = 1,
							right = 1,
						},
						color = function()
							local c = theme_mod.get().colors
							if vim.bo.modified then
								return { bg = c.red, fg = c.on_accent, gui = "bold" }
							end
						end,
					},
				},
				lualine_b = {
					{ "filename", file_status = false, path = 4 },
				},
				lualine_c = {},
				lualine_x = {},
				lualine_y = {},
				lualine_z = {},
			},
		})
	end,
}
