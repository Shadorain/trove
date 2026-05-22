<h1 align="center">◆ trove</h1>

<p align="center">
  <em>a browseable hoard of your projects and AI coding sessions</em><br>
  <sub>Claude · Gemini · Codex · Herdr · Zellij · Tmux · ESC to nope-out</sub>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/rust-1.85+-orange?logo=rust&logoColor=white" alt="rust 1.85+">
  <img src="https://img.shields.io/badge/license-MIT-green" alt="MIT licensed">
  <img src="https://img.shields.io/badge/providers-claude%20·%20gemini%20·%20codex-blue" alt="multi-provider">
  <img src="https://img.shields.io/badge/multiplexer-herdr%20·%20zellij%20·%20tmux-purple" alt="multiplexer friendly">
</p>

<p align="center">
  <img src="docs/demo.gif" alt="trove demo" width="780">
</p>

---

## ✨ what is this

You have a folder full of projects. Each project has a pile of past AI
sessions — Claude, Gemini, Codex — each one a JSONL transcript with a UUID
for a name. "Resume where I left off on the homelab thing" should not require
`ls -la` and a moment of soul-searching.

**trove** is a TUI that:

- 📚 lists `~/projects/*` with their git status and last-touched time
- 💬 reads sessions for all enabled AI providers and shows each one's *first
  real prompt* as the title
- ⚡ resumes a session in place, or in a fresh multiplexer tab / split, with
  a single keypress

## 🎯 features

| | |
|---|---|
| 🤖 **multi-provider** | discovers Claude, Gemini, and Codex sessions side by side with colored badges `[C]` `[G]` `[X]` |
| 🔎 **smart titles** | session titles from JSONL transcripts; `summary` lines preferred; cached by mtime |
| 🪟 **multiplexer native** | `t`/`v`/`s` open new tab / right split / down split in Herdr, Zellij, or Tmux — auto-detected |
| 🔍 **live filter** | `/` opens fuzzy project filter; `ESC` clears |
| ↕️ **sort modes** | `o` cycles Activity → Name → Provider |
| 🌱 **gentle on disk** | reads only the first ~200 lines of each session file |
| 🧹 **clean exits** | `ESC` always drops you back to a normal shell |

## 🚀 install

### pre-built binary (no Rust needed)

```sh
curl -fsSL https://raw.githubusercontent.com/Shadorain/trove/main/install.sh | sh
```

Supports Linux x86\_64/aarch64 and macOS x86\_64/aarch64.

### from source

```sh
cargo install --git https://github.com/Shadorain/trove
```

## 🕹️ use

```sh
trove                 # 🪟  open the TUI
trove ls              # 📝  list project names
trove new myproj      # 🌱  scaffold ~/projects/myproj/.trove/
trove open myproj     # 🪄  print "cd … && claude --resume …"
```

### TUI keys

| key | what it does |
|-----|--------------|
| `j` `k` | move up / down in the focused list |
| `l` `h` | focus sessions panel / back to projects |
| `g` `G` | jump to top / bottom |
| `↵` / `r` | resume the selected session (or most recent for the project) |
| `t` | new multiplexer tab |
| `v` / `s` | right split / down split |
| `p` | ✨ create a new project |
| `n` | start a new session (uses the active provider) |
| `N` | 📝 edit `.trove/notes.md` for the project |
| `d` / `a` | 🗑️ delete · 📦 archive — works on projects **and** sessions |
| `/` | 🔍 filter projects live |
| `o` | cycle sort: Activity → Name → Provider |
| `Shift-TAB` | cycle active provider: Claude → Gemini → Codex → … |
| `q` / `ESC` | back out of sessions · then exit to shell |

> **Session delete/archive** (`d`/`a` while the sessions panel is focused) removes
> or moves the underlying `.jsonl` file — no CLI needed, works for all providers.

## 🐚 shell integration

`trove` writes a shell command to a temp file on exit instead of `cd`-ing
itself. Add this wrapper to your shell config so it gets eval'd:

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

### auto-launch in every fresh Herdr / Zellij pane

```zsh
if [[ -o interactive && (-n "$HERDR_ENV" || -n "$ZELLIJ") && -z "$TROVE_BOOTSTRAPPED" ]]; then
    export TROVE_BOOTSTRAPPED=1
    trove
fi
```

## ⚙️ configuration

Config file: `~/.config/trove/config.toml`

```toml
[providers]
enabled = ["claude", "gemini", "codex"]  # remove any you don't use

[multiplexer]
type = "herdr"    # "herdr" | "zellij" | "tmux" | "none" | "" (auto-detect)
layout = ""       # optional: path to a zellij layout file

[ui]
sort = "activity"           # "activity" | "name" | "provider"
default_provider = "claude" # "claude" | "gemini" | "codex"
```

All fields are optional — trove uses sensible defaults when the file is absent.

| env var | purpose | default |
|---|---|---|
| `TROVE_PROJECTS_DIR` | where projects live | `~/projects` |
| `TROVE_ZELLIJ_LAYOUT` | fallback zellij layout for `t` | *(none)* |
| `EDITOR` | used by `N` (edit notes) | `vim` |

## 🪵 trivia

- The latest session gets a `●` dot; older ones get a humble `·`.
- A dirty git tree gets a `●` next to the project name — you'll know.
- Session titles are cached at `~/.cache/trove/titles.json`, invalidated by
  the file's `mtime`, so trove stays snappy across hundreds of sessions.
- Notes live at `.trove/notes.md` inside each project; falls back to
  `.claude/notes.md` for backwards compatibility.
- Originally called `proj-tui` and written in Python. Now Rust.

## 📜 license

MIT — see [LICENSE](LICENSE).
