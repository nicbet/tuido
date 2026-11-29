# Walkthrough: portable `make install`

## What changed and why
`install` used to be a single line, `sudo cp target/release/tuido /usr/local/bin/`. It had four problems:
- It always ran sudo.
- The destination was fixed: no per-user installs and no staged installs for packaging.
- It failed if `/usr/local/bin` didn't exist, which is the case on fresh Apple Silicon Macs.
- It was useless on Windows.

The target now follows the usual Makefile conventions and adds a matching `uninstall`.

## How the Makefile fits together

### Variables (top of the file)
- `PREFIX ?= /usr/local`, `BINDIR ?= $(PREFIX)/bin`, `INSTALL ?= install`. Because they use `?=`, values from the command line or the environment win.
- `DESTDIR` is not defined. It is simply empty unless the user passes it, which is how GNU-style staged installs work: `$(DESTDIR)$(BINDIR)`.

### Automatic `SUDO`
```make
ifeq ($(origin SUDO),undefined)
SUDO = $(if $(DESTDIR),,$(shell d='$(BINDIR)'; while [ ! -d "$$d" ]; do d=$$(dirname "$$d"); done; [ -w "$$d" ] || echo sudo))
endif
```
- `$(origin SUDO)` is `undefined` only if the user didn't set it. So `SUDO=` (no escalation) and `SUDO=doas` both bypass detection. `?=` couldn't do this, because it treats an explicit empty value the same as unset.
- If `DESTDIR` is set, the install is staged, and a staging folder must be writable by the person building. So we never escalate.
- Otherwise we walk up from `BINDIR` to the first folder that exists and check whether it's writable. Checking `BINDIR` itself would be wrong when it doesn't exist yet: `-w` on a missing path is false, so we'd ask for sudo even for `PREFIX=$HOME/.local`. The loop always ends, because `dirname` eventually reaches `/` or `.`.
- It's a recursive `=` variable, so the `$(shell …)` only runs when a recipe uses `$(SUDO)`. Other targets and the Windows branch never run it.

### Recipes
- **Unix:** `$(INSTALL) -d` creates the folder, and `$(INSTALL) -m 755` copies the binary and sets its mode. The `-d` and `-m` flags behave the same in GNU and BSD `install`. `uninstall` is `rm -f`, so running it again is harmless.
- **Windows** (`ifeq ($(OS),Windows_NT)`; Windows always sets `OS` in the environment): `cargo install --path . --locked` and `cargo uninstall tuido`. Make on Windows may run recipes with cmd.exe, where there is no `install(1)` and no POSIX shell. Cargo works the same from every shell. It installs into `%USERPROFILE%\.cargo\bin`, which rustup already adds to PATH. `--locked` builds with the versions in Cargo.lock. `PREFIX` and `DESTDIR` are ignored here on purpose.

## Key decisions
- **Automatic sudo instead of "never sudo".** The user chose this so `make install` works the same as before. Per-user installs (`PREFIX=$HOME/.local`) and packaging installs (`DESTDIR`) never prompt.
- **Cargo on Windows instead of documentation only.** The user chose this. It gives one command that works everywhere.
- **GNU make is required** (because of `ifeq` and `$(origin)`). macOS ships GNU make 3.81, which supports both, and the BSDs have `gmake`. The README says so.

## Verification
- **CI:** a new `install` job on ubuntu-latest and macos-latest. It runs `make install DESTDIR=$RUNNER_TEMP/stage`, runs the installed binary's `--version`, then `make uninstall` and checks the file is gone. The macOS job is what checks GNU make 3.81. Windows is left out because GitHub's Windows runners don't reliably have `make`.
- **Checked locally on Linux:**
  - Dry runs (`make -n`) for the default location, `PREFIX`, `DESTDIR`, `SUDO=doas`, `SUDO=`, a missing folder that isn't writable (gets sudo) and `OS=Windows_NT`.
  - Real installs into a DESTDIR and into a new nested PREFIX, then uninstall run twice. Everything went into temp folders that were deleted afterwards.

## Docs
README "From Source" now shows the default, per-user, staged and uninstall commands, the override variables and a note for Windows. The CHANGELOG `[Unreleased]` section has a `### Changed` entry, and `make help` lists `uninstall`.
