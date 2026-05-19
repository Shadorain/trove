# vhs tape — record the demo gif.
#   vhs docs/demo.tape       → writes docs/demo.gif

Output docs/demo.gif

Set Theme "Catppuccin Mocha"
Set FontSize 14
Set Width 1100
Set Height 640
Set TypingSpeed 35ms
Set PlaybackSpeed 1.0

# Open the TUI
Type "trove"
Enter
Sleep 1500ms

# Browse projects
Type "j"  Sleep 400ms
Type "j"  Sleep 400ms
Type "k"  Sleep 400ms

# Focus the session list, scan
Type "l"  Sleep 700ms
Type "j"  Sleep 400ms
Type "j"  Sleep 400ms
Type "k"  Sleep 400ms

# Back to projects, peek at a different one
Type "h"  Sleep 400ms
Type "j"  Sleep 400ms
Sleep 1500ms

# Exit
Escape
Sleep 800ms
