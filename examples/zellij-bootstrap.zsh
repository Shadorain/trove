# Example: auto-launch trove in every fresh zellij pane.
#
# Add the function and the bootstrap block at the bottom of your ~/.zshrc.
# ESC inside trove drops you to a normal shell at the current cwd.

trove() {
    local cmd="${1:-}"
    case "$cmd" in
        ls|new|open) command trove "$@"; return ;;
    esac
    if [[ -n "$cmd" && -d "${TROVE_PROJECTS_DIR:-$HOME/projects}/$cmd" ]]; then
        cd "${TROVE_PROJECTS_DIR:-$HOME/projects}/$cmd" \
            && eval "$(command trove open "$cmd")"
        return
    fi
    local _af
    _af=$(mktemp /tmp/trove-action.XXXXXX) || return 1
    command trove --action-file "$_af"
    if [[ -s "$_af" ]]; then
        eval "$(<"$_af")"
    fi
    rm -f "$_af"
}

# Every fresh interactive zsh inside zellij lands in trove. The
# TROVE_BOOTSTRAPPED marker prevents re-entry from subshells, nested
# zsh, or the shell that resumes after the TUI exits. Panes opened
# from inside the TUI via t/v/s run claude directly (no shell), so
# this block never fires for them.
if [[ -o interactive && -n "$ZELLIJ" && -z "$TROVE_BOOTSTRAPPED" ]]; then
    export TROVE_BOOTSTRAPPED=1
    trove
fi
