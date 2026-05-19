<h1 align="center">◆ trove</h1>

<p align="center">
  <em>a browseable hoard of your projects and Claude Code sessions</em><br>
  <sub>one Python file · zero dependencies · ESC to nope-out</sub>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/python-3.10+-blue?logo=python&logoColor=white" alt="python 3.10+">
  <img src="https://img.shields.io/badge/license-MIT-green" alt="MIT licensed">
  <img src="https://img.shields.io/badge/stdlib_only-curses-pink" alt="stdlib only">
  <img src="https://img.shields.io/badge/zellij-friendly-orange" alt="zellij friendly">
</p>

<p align="center">
  <img src="docs/demo.gif" alt="trove demo" width="780">
</p>

---

## ✨ what is this

You have a folder full of projects. Each project has a pile of past Claude
Code sessions, each one a JSONL transcript with a UUID for a name. "Resume
where I left off on the homelab thing" should not require `ls -la` and a
moment of soul-searching.

**trove** is a small curses TUI that:

- 📚 lists `~/projects/*` with their git status and last-touched time
- 💬 reads every Claude session for the selected project and shows its
  *first real prompt* as the title — so "fix the proj-tui script…"
  beats `a7d39d63-9456`
- ⚡ resumes a session in place, or in a fresh zellij tab / split, with
  a single keypress

## 🎯 features

| | |
|---|---|
| 🔎 **scan, don't guess** | session titles from the JSONL transcript, with `summary` lines preferred |
| 🪟 **zellij native** | `t`/`v`/`s` open new tab / vertical / horizontal split — claude starts directly, no shell in between |
| 🌱 **gentle on Claude** | reads only the first ~200 lines of each session, caches titles by mtime at `~/.cache/trove/titles.json` |
| 🧹 **clean exits** | ESC always drops you back to a normal shell at the current cwd |
| 🪶 **no deps** | one Python file, stdlib only (`curses`, `json`, `subprocess`) |

## 🚀 install

One-liner — no clone, no sudo:

```sh
curl -fsSL https://raw.githubusercontent.com/Shadorain/trove/main/trove \
  | install -Dm 755 /dev/stdin ~/.local/bin/trove
```

…or, the boring way:

```sh
git clone https://github.com/Shadorain/trove.git
sudo install -m 755 trove/trove /usr/local/bin/trove
```

Requires Python 3.10+. Optional friends: `git`, `zellij`, `claude`.

## 🕹️ use

```sh
trove                 # 🪟  open the TUI
trove ls              # 📝  list project names
trove new myproj      # 🌱  scaffold ~/projects/myproj/.claude/
trove open myproj     # 🪄  print "cd … && claude --resume …"
```

### TUI keys

| key | what it does |
|-----|--------------|
| `j` `k` `l` `h` | navigate · `l` jumps to the session list · `h` jumps back |
| `↵` / `r` | open project · or resume the selected session |
| `t` | 🪟 new zellij tab |
| `v` / `s` | 🗂️ vertical / horizontal split |
| `n` | ✨ create a new project |
| `N` | 📝 edit the project's `.claude/notes.md` |
| `d` / `a` | 🗑️ delete · 📦 archive (with `y/n` confirm) |
| `g` / `G` | jump to top · bottom of the focused list |
| `q` / `ESC` | back out of sessions · then exit to shell |

## 🐚 shell integration

`trove` writes a shell command (`cd … && claude --resume …`) to a temp
file on exit instead of `cd`-ing itself, so your shell needs a tiny
wrapper that eval's it. Here's a zsh function:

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

### 🪟 auto-launch in every fresh zellij pane

If you live in zellij, you can make every new pane open trove. ESC is
the escape hatch back to a plain shell:

```zsh
if [[ -o interactive && -n "$ZELLIJ" && -z "$TROVE_BOOTSTRAPPED" ]]; then
    export TROVE_BOOTSTRAPPED=1
    trove
fi
```

A complete example is in [`examples/zellij-bootstrap.zsh`](examples/zellij-bootstrap.zsh).

## ⚙️ configuration

| variable | purpose | default |
|---|---|---|
| `TROVE_PROJECTS_DIR` | where projects live | `~/projects` |
| `TROVE_ZELLIJ_LAYOUT` | zellij layout file for `t` (new tab) | *(none)* |
| `EDITOR` | used by `N` (edit notes) | `vim` |

Session titles are cached at `~/.cache/trove/titles.json` and invalidated
by the JSONL's `mtime`, so trove stays snappy even when you've got
hundreds of sessions.

## 🤔 how the titles work

Claude Code stores each session as a JSONL at
`~/.claude/projects/<encoded-cwd>/<uuid>.jsonl`. trove reads the first
hundred-ish lines, **skips** the noise…

- `<system-reminder>` blocks
- `<command-name>`, `<command-message>`, `<command-args>` (slash command stubs)
- `<bash-input>`, `<bash-stdout>`, `<bash-stderr>` (tool output)
- `Caveat: …` wrappers
- `{}` empty bodies
- `file-history-snapshot` and `attachment` entries

…and shows the first *real* user prompt — or the `summary` line if
Claude wrote one. If your first prompt was just `ls`, the title falls
back to `session <id>`. Sorry, can't help you there.

## 🎬 recording the demo gif

The demo at the top is recorded with
[vhs](https://github.com/charmbracelet/vhs):

```sh
vhs docs/demo.tape          # writes docs/demo.gif
```

The tape lives at [`docs/demo.tape`](docs/demo.tape) — tweak the
`Width` / `Height` / `Theme` for your terminal. The `.gif` is
gitignored, so commit the `.tape` and let viewers regenerate if they
want.

## 🪵 trivia

- The brand glyph is `◆`. The accent color is pink (256-term `211`).
  Fight me about it.
- The latest session gets a `●` dot; older ones get a humble `·`.
- Dirty git working tree gets a yellow `●` next to the project name in
  the list — you'll know.
- The thing was originally called `proj-tui`. We renamed.

## 📜 license

MIT — see [LICENSE](LICENSE). Do whatever you want, just don't sue me
when your `.archive/` gets a little too archived.
