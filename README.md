# trove

A browseable hoard of your projects and Claude Code sessions — a small,
fast curses TUI in one Python file. Pick a project, scan its previous
Claude sessions, and resume the one you want — in place, in a new tab,
or in a split.

<p align="center">
  <img src="docs/demo.gif" alt="trove demo" width="720">
</p>

## What it does

- Lists everything in `~/projects/` (configurable).
- Per project: git branch + dirty/clean, last-modified, an optional notes
  blurb from `<project>/.claude/notes.md`, and a list of Claude Code
  sessions with the *first real prompt* of each shown as the title.
- Pick a session → resume it. Pick a project → resume its latest session.
- New tab (`t`) or split (`v`/`s`) sends `claude --resume <id>` directly
  to a fresh zellij pane.
- Spell out shell-only operations too: `trove ls`, `trove new <name>`,
  `trove open <name>` (prints the cd+resume snippet).

## Install

`trove` is a single Python file. Drop it on your `PATH`:

```sh
git clone https://github.com/Shadorain/trove.git
sudo install -m 755 trove/trove /usr/local/bin/trove
# or, no sudo:
install -Dm 755 trove/trove ~/.local/bin/trove
```

Requires Python 3.10+ (stdlib only — `curses`, `json`, `subprocess`).
Optional integrations: `git`, `zellij`, `claude`.

## Use

```sh
trove                 # open the TUI
trove ls              # list project names
trove new myproj      # scaffold ~/projects/myproj/.claude/
trove open myproj     # print "cd … && claude --resume …" (for eval'ing)
```

### TUI keys

| Key       | Action                                                 |
| --------- | ------------------------------------------------------ |
| `j/k/l/h` | navigate (`l` → sessions list, `h` → back)             |
| `↵` / `r` | open project / resume the selected session             |
| `t`       | open in a new zellij tab                               |
| `v` / `s` | open in a vertical / horizontal split                  |
| `n`       | create a new project                                   |
| `N`       | edit the project's `.claude/notes.md`                  |
| `d` / `a` | delete / archive (with `y/n` confirmation)             |
| `g` / `G` | jump to top / bottom of the focused list               |
| `q` / `ESC` | back out of sessions; from projects, exit to shell   |

## Shell integration

`trove` writes a shell command (`cd … && claude --resume …`) to a temp
file on exit instead of `cd`-ing itself, so your shell needs a tiny
wrapper that eval's that file. Here's a zsh function (works the same in
bash with minor tweaks):

```zsh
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
```

### Auto-launch in every fresh zellij pane

If you live in zellij, you can have every new pane open trove (with `ESC`
as the escape hatch back to a plain shell). Add this to the end of your
`.zshrc`:

```zsh
if [[ -o interactive && -n "$ZELLIJ" && -z "$TROVE_BOOTSTRAPPED" ]]; then
    export TROVE_BOOTSTRAPPED=1
    trove
fi
```

A more complete example is in [`examples/zellij-bootstrap.zsh`](examples/zellij-bootstrap.zsh).

## Configuration

| Variable               | Purpose                                            | Default        |
| ---------------------- | -------------------------------------------------- | -------------- |
| `TROVE_PROJECTS_DIR`   | Where projects live                                | `~/projects`   |
| `TROVE_ZELLIJ_LAYOUT`  | Zellij layout file used for `t` (new tab)          | *(none)*       |
| `EDITOR`               | Used by `N` (edit notes)                           | `vim`          |

Session titles are cached at `~/.cache/trove/titles.json` and invalidated
by the JSONL's `mtime`, so opening trove is fast even with hundreds of
sessions.

## How session titles are derived

Claude Code stores each session as a JSONL transcript at
`~/.claude/projects/<encoded-cwd>/<uuid>.jsonl`. trove reads the first
hundred-ish lines of each file, skips meta entries (system reminders,
slash-command stubs, tool stdout, file snapshots) and shows the first
real user prompt as the title — or the `summary` line if Claude wrote
one.

If the only thing you said was `ls`, the title falls back to
`session <id>`.

## Recording the demo gif

The demo at the top is recorded with [vhs](https://github.com/charmbracelet/vhs):

```sh
# install vhs first (https://github.com/charmbracelet/vhs#installation)
vhs docs/demo.tape          # writes docs/demo.gif
```

The tape file lives at [`docs/demo.tape`](docs/demo.tape) — tweak it for
your terminal size / theme.

## License

MIT — see [LICENSE](LICENSE).
