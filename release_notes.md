## trove: Multi-Provider AI Sessions + Multiplexer Plugins

Support for Gemini and Codex sessions alongside Claude, a configurable
multiplexer plugin system (Herdr, Zellij, Tmux), and a polished UI.

**Multi-provider session discovery**

- Sessions from Claude, Gemini, and Codex are discovered automatically and
  shown side by side with colored provider badges: `[C]` `[G]` `[X]`
- Resume commands are provider-aware: `claude --resume UUID`,
  `codex resume UUID`, or just `gemini` (no resume flag)
- `Shift-TAB` cycles the active provider (Claude → Gemini → Codex → …).
  The `n` key always starts a new session using the active provider.
- Default provider is configurable via `ui.default_provider` in
  `~/.config/trove/config.toml`

**Session delete and archive**

- `d` / `a` while the sessions panel is focused deletes or archives the
  session — implemented by removing / moving the underlying `.jsonl` file,
  so it works for all providers without any CLI calls
- Archived sessions go to `~/.trove/archived-sessions/`

**Multiplexer plugin system**

- Multiplexer is now configurable: `type = "herdr" | "zellij" | "tmux" | "none"`
  in `~/.config/trove/config.toml`; defaults to auto-detection via env vars
  (`$HERDR_ENV` → `$ZELLIJ` → `$TMUX`)
- **Herdr** support added: `t`/`v`/`s` open via `herdr agent start` with
  `--split right/down` for splits and a new tab context for `t`
- **Tmux** support added: `tmux new-window`, `split-window -h/-v`

**UI and navigation**

- `/` opens a live fuzzy project filter; `ESC` clears it; match count shown
  in title bar as `N/Total`
- `o` cycles sort modes: Activity → Name → Provider
- `g` / `G` jump to top / bottom of the focused list
- Session count badge shown next to each project name: `▸ myproject [3]`
- Title bar always shows the active provider in its accent color
- Footer hints update contextually (filter mode, sessions focus, etc.)
- Keys highlighted in the footer hints for quick scanning
- `BorderType::Rounded` dialogs for confirm and new-project prompts

**Config file**

- `~/.config/trove/config.toml` is loaded at startup with typed fields
  (`SortMode`, `Provider`, `MultiplexerKind` enums — no string parsing)
- All fields are optional with sensible defaults

**Notes path**

- Notes now live at `.trove/notes.md` inside each project directory
- Falls back to `.claude/notes.md` for backwards compatibility
- New projects create a `.trove/` directory

---

## trove: A Fast & Modular Project Navigator (Rust Rewrite)

This release marks a significant milestone: `trove` has been entirely rewritten in Rust, moving from its original Python implementation to a more performant and maintainable codebase.

The goal of this refactoring was to drastically improve the responsiveness and efficiency of the TUI, while retaining all the beloved features that make `trove` an indispensable tool for navigating your projects and Claude Code sessions.

**Key Changes & Improvements:**

*   **Performance Boost:** Experience a snappier, more fluid user interface thanks to Rust's native speed. Project listing, Git status checks, and session title loading are now significantly faster.
*   **Modular Architecture:** The codebase is now cleanly separated into distinct modules (`app`, `config`, `data`, `models`, `ui`), enhancing maintainability and future extensibility.
*   **Robust Error Handling:** Utilizes `anyhow` for comprehensive and user-friendly error reporting.
*   **Enhanced Caching:** Claude session titles are now efficiently cached on disk (`~/.cache/trove/titles.json`) and intelligently invalidated based on file modification times.
*   **Updated Keybindings:**
    *   `p`: Create a new project (previously `n`).
    *   `n`: Start a new Claude session within the selected project.
    *   `N`: Edit project notes (functionality remains the same).
*   **Zellij Integration:** Seamlessly open projects or sessions in new Zellij tabs or splits (`t`, `v`, `s`).
*   **Project Management:** Quickly delete (`d`) or archive (`a`) projects with confirmation.

**Installation:**

Refer to the [README.md](https://github.com/Shadorain/trove/blob/main/README.md) for detailed installation instructions, including a `curl` one-liner for pre-built binaries on Linux and macOS, and instructions for building from source.

**Note on macOS binaries:** Currently, only Linux `x86_64-unknown-linux-musl` binaries are automatically built and attached to releases. macOS users can build from source using `cargo install --path .` or contribute cross-compilation workflows.
