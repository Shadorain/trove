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
