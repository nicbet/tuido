# Walkthrough: copy todo text with `c`

## What was built
In normal mode, pressing `c` copies the selected todo's text to the system clipboard. The text is copied without its due date or status markers. If the copy worked, the Info panel shows `Copied "<text>"`, shortened with the same `quoted()` helper the undo labels use. If every copy method failed, it shows an error. If no todo is selected or visible (empty list, or everything hidden), `c` does nothing.

## How the pieces fit

### `src/clipboard.rs` (new)
`copy(text) -> Result<(), String>` is the only public function. It works in two stages:

1. **Native helpers.** `helpers()` builds a list of programs to try, based on the environment:
   - `pbcopy` on macOS
   - `wl-copy` if `WAYLAND_DISPLAY` is set
   - `xclip`, then `xsel`, if `DISPLAY` is set
   - `clip.exe` if `WSL_DISTRO_NAME` is set

   `run_helper` pipes the text into each one's stdin and returns at the first that exits successfully. A program that isn't installed fails at `spawn()` and the next one is tried. Stdout and stderr go to null, because anything a helper prints would draw over the ratatui screen.

2. **OSC 52 fallback.** If no helper worked, `osc52_sequence` builds `ESC ] 52 ; c ; <base64> BEL` and writes it to stdout. When `TMUX` is set, the sequence is wrapped in tmux's DCS passthrough (`ESC P tmux; … ESC \`), with inner ESCs doubled, so tmux passes it on to the outer terminal. This is the path that makes copying work over SSH.

Base64 is written by hand (about 15 lines) so the crate needs no new dependency. It is tested against the RFC 4648 vectors plus a multi-byte UTF-8 string.

### `src/app.rs`
- `App` has a new field `clipboard: fn(&str) -> Result<(), String>`. `App::new` sets it to `clipboard::copy`.
- `copy_selected()` reads `selected_todo()`, which already respects view filters, so a hidden selection is a no-op. It calls the function and sets an info or error message.
- `handle_normal_key` maps `KeyCode::Char('c')`. Ctrl+C already falls into the earlier `Char(_) if ctrl => {}` arm, so it stays unbound.

### Other files
`src/main.rs` registers the module. The help text in `src/ui.rs`, the README key list and the CHANGELOG `[Unreleased]` section mention the new key.

## Key decisions
- **Native helpers first, then OSC 52; no `arboard`.** `arboard` pulls in a large dependency tree and needs feature flags for Wayland. On X11 it also loses the copied text when the process exits, because the owning process must stay alive to serve the clipboard. OSC 52 on its own can't report failure and is ignored by VTE terminals such as GNOME Terminal. Using both covers local desktops and SSH sessions with no new dependencies.
- **Waiting on helpers is safe.** `wl-copy` and `xclip` fork a background process that keeps owning the selection, and the parent exits once it has read stdin. So `child.wait()` returns at once, and the copied text outlives tuido.
- **"Copied" may be optimistic.** OSC 52 has no reply, so on that path success can't be confirmed. Since there is nothing left to fall back to, we report success.
- **Copying is not a change.** It doesn't save or add an undo entry. A test checks that `u` after `c` leaves the list unchanged.
- **The clipboard function is injected as a plain `fn` pointer, not a trait object.** It keeps `App` simple. Because a `fn` can't capture state, the tests record copies in a `thread_local!` (`COPIED`), which also keeps parallel tests apart.

## Testing
- Three app tests:
  - copying the text without changing the list or undo state
  - showing the error message when copying fails
  - doing nothing with no visible selection, and ignoring Ctrl+C
- Two clipboard tests: base64 vectors and the plain and tmux OSC 52 sequences.
- Checked by hand: drove the real binary in tmux on Wayland and confirmed with `wl-paste` that exactly the todo text was on the clipboard.
