# ============================================================
#  10-dnf.sh  —  Debian / Ubuntu Package Management
# ============================================================

alias dnf='sudo dnf'
alias update='sudo dnf update && sudo dnf upgrade -y'
alias install='sudo dnf install -y'
alias remove='sudo dnf remove -y'
alias purge='sudo dnf purge -y'
alias autoremove='sudo dnf autoremove -y'
alias search='dnf search'

# ------------------------------------------------------------
# sysupdate — full system clean-up in one command
# update → upgrade → autoremove → autoclean
# ------------------------------------------------------------
sysupdate() {
    echo "➜  Updating package lists..."
    sudo dnf update || return 1
    echo "➜  Upgrading packages..."
    sudo dnf upgrade -y
    echo "➜  Removing unused packages..."
    sudo dnf autoremove -y
    echo "➜  Cleaning dnf cache..."
    sudo dnf autoclean -y
    echo "✔  System fully updated."
}
