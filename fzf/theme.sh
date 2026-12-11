# Dynamic fzf theme loader — follows ~/.config/themes/current.toml via FZF_DEFAULT_OPTS_FILE.
if [ -f "$HOME/.config/fzf/opts" ]; then
    export FZF_DEFAULT_OPTS_FILE="$HOME/.config/fzf/opts"
    unset FZF_DEFAULT_OPTS 2>/dev/null || true
fi
