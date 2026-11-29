# Portable `make install`

## What
Rewrite the `install` target so it follows the usual Makefile conventions on Linux, macOS and the BSDs (using GNU make), and works on Windows too. Add an `uninstall` target.

## Why
Today `install` runs `sudo cp target/release/tuido /usr/local/bin/`:
- It always runs sudo, even when the folder is already writable or sudo doesn't exist.
- The location is fixed, so you can't install for one user and package builds can't stage files.
- It fails when `/usr/local/bin` is missing (fresh Apple Silicon Macs).
- It doesn't work at all on Windows.

## Acceptance Criteria
- `make install` installs to `/usr/local/bin/tuido` with mode 755 and creates the folder if it's missing.
- sudo is used only if the nearest existing folder on the install path isn't writable. If `DESTDIR` is set, sudo is never used.
- `make install PREFIX=~/.local` installs to `~/.local/bin` without sudo.
- `make install DESTDIR=/tmp/stage` installs to `/tmp/stage/usr/local/bin/tuido` without sudo.
- `BINDIR` and `SUDO` can be overridden. `SUDO=` turns sudo off; `SUDO=doas` uses doas instead.
- `make uninstall` removes the file it installed, with the same sudo rule.
- On Windows (`OS=Windows_NT`), `make install` runs `cargo install --path . --locked` and `make uninstall` runs `cargo uninstall tuido`. This works from cmd, PowerShell or MSYS.
- `make help`, the README "From Source" section and the CHANGELOG are updated.
- CI runs `make install DESTDIR=…` and `make uninstall` on Ubuntu and macOS.

## Flow
1. Makefile:
   - Variables `PREFIX ?= /usr/local`, `BINDIR ?= $(PREFIX)/bin`, `INSTALL ?= install`.
   - `ifeq ($(OS),Windows_NT)` selects cargo-based recipes. Otherwise use `$(INSTALL) -d` and `$(INSTALL) -m 755`.
   - Sudo auto-detection lives in the shell recipe:
     1. If `SUDO` was given on the command line or in the environment, use it.
     2. Otherwise, if `DESTDIR` is set, use no sudo.
     3. Otherwise, walk up from `$(BINDIR)` to the first folder that exists. Use `sudo` only if that folder isn't writable.
2. README: replace the hard-coded `sudo cp` with examples of `make install`, `PREFIX=~/.local`, `DESTDIR` and `uninstall`. Add a note for Windows.
3. CHANGELOG `[Unreleased]` → `### Changed`.
4. ci.yml: a new `install` job running on `ubuntu-latest` and `macos-latest`.

## Decisions
- **Automatic sudo, not "never sudo".** The user chose this so that `make install` keeps working as it does today. Rootless and packaging installs never prompt.
- **`install(1)`, not `cp`.** It sets the mode and creates folders. BSD and GNU `install` both accept `-d` and `-m`.
- **Windows uses cargo.** The user chose this. Make on Windows may run recipes in cmd.exe, which has no `install` and no POSIX shell. `cargo install` puts the binary in `~/.cargo/bin`, which rustup already adds to PATH. `PREFIX` and `DESTDIR` are ignored there. `--locked` makes it build with the versions in Cargo.lock.
- **The Makefile needs GNU make** (it uses `ifeq`). macOS ships GNU make 3.81, which supports it, and BSD users run `gmake`. The README says so.
- **The CI job covers macOS**, the platform that can't be tested locally. Windows is left out of CI because GitHub's Windows runners don't reliably provide `make`.

## Edge Cases
- MEDIUM: `PREFIX=~/.local` — the shell expands `~` before make sees it. If it's quoted, make gets a literal `~`. The README examples use `$HOME`.
- LOW: when sudo is needed but missing, the command fails with "sudo: not found". The fix is to pass `SUDO=` with a writable `PREFIX`, or `SUDO=doas`.
- LOW: `uninstall` when nothing is installed: `rm -f` succeeds silently.
