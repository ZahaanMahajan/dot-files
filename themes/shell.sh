# Unified theme switcher helpers — sourced from ~/.bashrc

case ":$PATH:" in
    *":$HOME/.config/themes/bin:"*) ;;
    *) export PATH="$HOME/.config/themes/bin:$PATH" ;;
esac
case ":$PATH:" in
    *":$HOME/.config/themes/target/release:"*) ;;
    *) export PATH="$HOME/.config/themes/target/release:$PATH" ;;
esac

_theme_sync_fzf() {
    if [ -f "$HOME/.config/fzf/theme.sh" ]; then
        . "$HOME/.config/fzf/theme.sh"
    fi
}

_theme_sync_fzf

unalias theme 2>/dev/null || true
theme() {
    command theme "$@"
    local rc=$?
    _theme_sync_fzf
    return "$rc"
}

alias themes='theme list'

unalias theme-tui 2>/dev/null || true
theme-tui() {
    theme tui "$@"
}

unalias toggle-transparency 2>/dev/null || true
toggle-transparency() {
    theme transparent toggle "$@"
}
