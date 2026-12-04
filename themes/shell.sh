# Unified theme switcher helpers — sourced from ~/.bashrc

case ":$PATH:" in
    *":$HOME/.config/themes/bin:"*) ;;
    *) export PATH="$HOME/.config/themes/bin:$PATH" ;;
esac

alias themes='theme list'

unalias toggle-transparency 2>/dev/null || true
toggle-transparency() {
    theme transparent toggle "$@"
}
