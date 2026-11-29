# Copy todo text (`c`)

## What
In normal mode, `c` copies the selected todo's text to the system clipboard. The Info panel then shows `Copied "<text>"`, or an error if copying failed.

## Why
Users want to paste a todo's text into other tools (chat, tickets, commit messages) without retyping it.

## Acceptance Criteria
- `c` with a todo selected copies exactly `todo.text`: no due date and no status markers.
- If the copy worked, the Info message reads `Copied "<text>"`, shortened by `quoted()` like undo labels are.
- With an empty or fully hidden list, `c` does nothing and no message is shown.
- Copying doesn't change the todo list, doesn't save to disk and adds no undo entry.
- Ctrl+C is still ignored, following the existing "only explicitly bound Ctrl shortcuts act" rule.
- `c` is listed in the help screen, the README keybinding table and the CHANGELOG.

## Flow
1. New module `src/clipboard.rs` with `copy(text) -> Result<(), String>`:
   - It first tries a native helper by piping the text to its stdin. The first one found is used: `pbcopy` (macOS), `wl-copy` (if `WAYLAND_DISPLAY` is set), `xclip -selection clipboard` / `xsel --clipboard --input` (if `DISPLAY` is set), `clip.exe` (WSL).
   - If no helper is found, it falls back to an OSC 52 escape sequence written to stdout. This also works over SSH. It is wrapped for tmux when `TMUX` is set.
   - It returns Err only if every option failed.
2. `App` takes the copy step as an injected function (`clipboard: fn(&str) -> Result<(), String>`) so tests can capture the copied text without touching the real clipboard. `App::new` defaults to `clipboard::copy`.
3. `handle_normal_key`: `KeyCode::Char('c') => self.copy_selected()`.
4. `ui.rs` HELP_TEXT, README, CHANGELOG.

## Decisions
- **Native helpers first, then OSC 52; no crate such as `arboard`.** `arboard` adds a large dependency tree, needs feature flags for Wayland, and on X11 the copied text is lost when the process exits. OSC 52 alone fails silently on VTE terminals (GNOME Terminal) and can't report errors. Using both covers local and SSH sessions with no new dependencies.
- **Helpers run detached.** `wl-copy` and `xclip` fork and keep owning the selection, so we only wait for them to take stdin and exit. Their stdout/stderr go to null so they can't draw over the TUI.
- **The text only.** The due date is visible in the Info panel and can be re-entered with `r`.

## Edge Cases
- MEDIUM: OSC 52 can't confirm success. We report "Copied" anyway, because there's nothing left to fall back to.
- LOW: Multi-byte or long text is fine: OSC 52 base64-encodes it, and the helpers receive raw UTF-8.

## Assumptions
- Base64 is encoded by hand (a small function) so no dependency is needed.
