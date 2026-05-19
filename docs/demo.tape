# vhs tape — record the demo gif.
#   vhs docs/demo.tape       → writes docs/demo.gif

Output docs/demo.gif

Set Theme "Catppuccin Mocha"
Set FontSize 14
Set Width 1200
Set Height 700
Set TypingSpeed 40ms
Set PlaybackSpeed 1.0

# ── boot the TUI ───────────────────────────────────────────────────────
Type "trove"
Enter
Sleep 1800ms

# ── browse projects ────────────────────────────────────────────────────
# slide down through the list so the cursor + dirty-tree dots are visible
Type "j"   Sleep 350ms
Type "j"   Sleep 350ms
Type "j"   Sleep 350ms
Type "k"   Sleep 600ms

# ── jump into the session list — the headline feature ──────────────────
Type "l"   Sleep 1200ms
Type "j"   Sleep 450ms
Type "j"   Sleep 450ms
Type "j"   Sleep 450ms
Type "k"   Sleep 600ms

# ── back to projects, peek at a different one ──────────────────────────
Type "h"   Sleep 500ms
Type "j"   Sleep 400ms
Type "l"   Sleep 900ms
Sleep 900ms

# ── show the new-project prompt, then bail out ─────────────────────────
Type "h"   Sleep 400ms
Type "n"   Sleep 1100ms
Type "demo-project"  Sleep 900ms
Escape     Sleep 700ms

# ── one final scan, then exit cleanly ──────────────────────────────────
Type "G"   Sleep 700ms
Type "g"   Sleep 700ms
Escape
Sleep 1000ms
