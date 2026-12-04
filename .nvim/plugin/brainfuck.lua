local group = vim.api.nvim_create_augroup("Brainfuck", { clear = true })

-- Detect .bf files
vim.api.nvim_create_autocmd({ "BufNewFile", "BufRead" }, {
    group = group,
    pattern = "*.bf",
    callback = function()
        vim.bo.filetype = "brainfuck"
    end,
})

-- Apply the syntax rules whenever a brainfuck buffer is opened
vim.api.nvim_create_autocmd("FileType", {
    group = group,
    pattern = "brainfuck",
    callback = function(args)
        vim.api.nvim_buf_call(args.buf, function()
            --       vim.cmd([=[
            --   syntax clear
            --   syntax match bfPointer /[<>]/
            --   syntax match bfArith   /[+-]/
            --   syntax match bfIO      /[.,]/
            --   syntax match bfLoop    /[\[\]]/
            --   syntax match bfComment /[^<>+\-.,\[\]]\+/
            -- ]=])
            vim.cmd([=[
        syntax clear
        syntax match Identifier /[<>]/
        syntax match Number   /[+-]/
        syntax match String      /[.,]/
        syntax match Statement    /[\[\]]/
        syntax match Comment /[^<>+\-.,\[\]]\+/
      ]=])
        end)
        vim.b[args.buf].current_syntax = "brainfuck"
    end,
})

-- Link the groups to standard highlight groups, respecting the user's colorscheme
for name, link in pairs({
    bfPointer = "Identifier",
    bfArith = "Number",
    bfIO = "String",
    bfLoop = "Statement",
    bfComment = "Comment",
}) do
    vim.api.nvim_set_hl(0, name, { link = link, default = true })
end
