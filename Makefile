# Makefile for tuido - TUI Todo App

.PHONY: all build debug check lint test clean run install uninstall demo help

# Install location (GNU conventions). Override on the command line, e.g.
#   make install PREFIX=$$HOME/.local    or    make install DESTDIR=pkg/
PREFIX  ?= /usr/local
BINDIR  ?= $(PREFIX)/bin
INSTALL ?= install

# Privilege escalation for install/uninstall: empty unless the nearest
# existing directory on the install path is not writable. Never used with
# DESTDIR (staged installs). Override with SUDO= (none) or SUDO=doas.
ifeq ($(origin SUDO),undefined)
SUDO = $(if $(DESTDIR),,$(shell d='$(BINDIR)'; while [ ! -d "$$d" ]; do d=$$(dirname "$$d"); done; [ -w "$$d" ] || echo sudo))
endif

# Default target
all: build

# Build release binary
build:
	cargo build --release

# Build debug binary
debug:
	cargo build

# Check code without building
check:
	cargo check

# Run linter
lint:
	cargo clippy -- -D warnings

# Run tests
test:
	cargo test

# Clean build artifacts
clean:
	cargo clean

# Run the application
run:
	cargo run

ifeq ($(OS),Windows_NT)
# Windows: no install(1) or POSIX shell guaranteed; cargo installs into
# %USERPROFILE%\.cargo\bin, which rustup puts on PATH.
install:
	cargo install --path . --locked

uninstall:
	cargo uninstall tuido
else
# Install the release binary to $(DESTDIR)$(BINDIR)
install: build
	$(SUDO) $(INSTALL) -d "$(DESTDIR)$(BINDIR)"
	$(SUDO) $(INSTALL) -m 755 target/release/tuido "$(DESTDIR)$(BINDIR)/tuido"

uninstall:
	$(SUDO) rm -f "$(DESTDIR)$(BINDIR)/tuido"
endif

# Record the README demo GIF (requires vhs)
demo: build
	vhs demo/demo.tape

# Show help
help:
	@echo "Available targets:"
	@echo "  all      - Build release binary (default)"
	@echo "  build    - Build release binary"
	@echo "  debug    - Build debug binary"
	@echo "  check    - Check code without building"
	@echo "  lint     - Run clippy linter"
	@echo "  test     - Run tests"
	@echo "  clean    - Clean build artifacts"
	@echo "  run      - Run the application"
	@echo "  install  - Install binary to \$$(DESTDIR)\$$(BINDIR) (default /usr/local/bin)"
	@echo "  uninstall - Remove the installed binary"
	@echo "  demo     - Record the README demo GIF (requires vhs)"
	@echo "  help     - Show this help"