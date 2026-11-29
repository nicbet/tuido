//! Copies text to the system clipboard without extra dependencies: a native
//! helper program when one is available, otherwise an OSC 52 terminal escape
//! (which also works over SSH, but cannot report failure).

use std::env;
use std::io::{self, Write};
use std::process::{Command, Stdio};

/// Copies `text` to the clipboard. Errors only if every method failed.
pub fn copy(text: &str) -> Result<(), String> {
    for (program, args) in helpers() {
        if run_helper(program, args, text).is_ok() {
            return Ok(());
        }
    }
    copy_osc52(text).map_err(|e| format!("Failed to copy to clipboard: {}", e))
}

/// Native helpers worth trying in this environment, most specific first.
fn helpers() -> Vec<(&'static str, &'static [&'static str])> {
    let mut list: Vec<(&'static str, &'static [&'static str])> = Vec::new();
    if cfg!(target_os = "macos") {
        list.push(("pbcopy", &[]));
    }
    if env::var_os("WAYLAND_DISPLAY").is_some() {
        list.push(("wl-copy", &[]));
    }
    if env::var_os("DISPLAY").is_some() {
        list.push(("xclip", &["-selection", "clipboard"]));
        list.push(("xsel", &["--clipboard", "--input"]));
    }
    if env::var_os("WSL_DISTRO_NAME").is_some() {
        list.push(("clip.exe", &[]));
    }
    list
}

/// Pipes `text` into `program`. Output is discarded so it cannot draw over
/// the TUI. `wl-copy`/`xclip` fork a background owner of the selection, so
/// waiting for the parent to exit returns promptly.
fn run_helper(program: &str, args: &[&str], text: &str) -> io::Result<()> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes())?;
    }
    let status = child.wait()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{} exited with {}", program, status)))
    }
}

fn copy_osc52(text: &str) -> io::Result<()> {
    let sequence = osc52_sequence(text, env::var_os("TMUX").is_some());
    let mut stdout = io::stdout();
    stdout.write_all(sequence.as_bytes())?;
    stdout.flush()
}

/// The OSC 52 "set clipboard" sequence, wrapped in a DCS passthrough for tmux.
fn osc52_sequence(text: &str, tmux: bool) -> String {
    let osc = format!("\x1b]52;c;{}\x07", base64(text.as_bytes()));
    if tmux {
        format!("\x1bPtmux;{}\x1b\\", osc.replace('\x1b', "\x1b\x1b"))
    } else {
        osc
    }
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i)) as usize & 63] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc4648_vectors() {
        let cases = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
            ("café ✓", "Y2Fmw6kg4pyT"),
        ];
        for (input, expected) in cases {
            assert_eq!(base64(input.as_bytes()), expected, "input {:?}", input);
        }
    }

    #[test]
    fn osc52_sequence_plain_and_tmux() {
        assert_eq!(osc52_sequence("foo", false), "\x1b]52;c;Zm9v\x07");
        assert_eq!(osc52_sequence("foo", true), "\x1bPtmux;\x1b\x1b]52;c;Zm9v\x07\x1b\\");
    }
}
