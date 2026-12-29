# leptonica-sys

[![crates.io](https://img.shields.io/crates/v/leptonica-sys.svg)](https://crates.io/crates/leptonica-sys)
[![docs.rs](https://docs.rs/leptonica-sys/badge.svg)](https://docs.rs/leptonica-sys)
[![CI](https://github.com/ccouzens/leptonica-sys/actions/workflows/rust.yml/badge.svg)](https://github.com/ccouzens/leptonica-sys/actions/workflows/rust.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Raw Rust FFI bindings to the system [Leptonica](http://www.leptonica.org/) C library (`links = "lept"`), generated with `bindgen` from [allheaders.h](https://github.com/DanBloomberg/leptonica/blob/master/src/allheaders.h).

For a safe, thin Rust wrapper over these bindings, use [`leptonica-plumbing`](https://crates.io/crates/leptonica-plumbing).

## Ecosystem

Part of a minimal, layered set of system-linked Rust bindings for Leptonica and Tesseract:

```
leptonica-sys ──┬──► leptonica-plumbing
                │              │
                └──► tesseract-sys ──► tesseract-plumbing
```

- **Rust edition:** 2024 (MSRV `1.85`)
- **Build model:** Links against system Leptonica via `pkg-config` (Unix) or `vcpkg` (Windows); no build-time downloads
- **CI:** Tested on Ubuntu (`x86_64` and `arm64`), Arch Linux, macOS (`arm64`), Windows (`x64` `vcpkg` dynamic and static), and FreeBSD 14, with Valgrind leak checks on `ubuntu-x86_64`

## Building

This crate links to the C library Leptonica and uses `bindgen` (`libclang`) to generate bindings.

### Linux

On Ubuntu / Debian and derivatives:

```bash
sudo apt-get install libleptonica-dev clang libclang-dev pkg-config
```

On Fedora:

```bash
sudo dnf install leptonica-devel clang pkgconf
```

On Arch Linux (the library name difference `-lleptonica` vs `-llept` is handled automatically via `pkg-config`):

```bash
sudo pacman -S leptonica clang pkgconf
```

*(If you installed Leptonica to a custom prefix, set `PKG_CONFIG_PATH=/path-to-lib/pkgconfig`.)*

### macOS (Homebrew)

```bash
brew install leptonica pkg-config
```

### FreeBSD

```bash
pkg install pkgconf llvm leptonica
```

### Android (Termux)

```bash
pkg install libclang leptonica-dev
```

### Windows

On Windows, this library uses Microsoft's [vcpkg](https://github.com/microsoft/vcpkg) to provide Leptonica.

Please install [vcpkg](https://github.com/microsoft/vcpkg) and **set up user-wide integration** (`vcpkg integrate install`) or the [`vcpkg` crate](https://crates.io/crates/vcpkg) won't be able to find the library.

```cmd
REM from the vcpkg directory

REM 64 bit (dynamic)
.\vcpkg install leptonica:x64-windows

REM 64 bit (static)
.\vcpkg install leptonica:x64-windows-static
```

For dynamic linking:

```cmd
SET VCPKGRS_DYNAMIC=true
```

For statically linked libraries:

```cmd
SET RUSTFLAGS=-Ctarget-feature=+crt-static
```

If you prefer to compile Leptonica yourself (for example, when using `clang-cl.exe`), set `LEPTONICA_INCLUDE_PATHS`, `LEPTONICA_LINK_PATHS`, and `LEPTONICA_LINK_LIBS` (comma-separated):

```cmd
set LEPTONICA_INCLUDE_PATHS=D:\leptonica\build\include
set LEPTONICA_LINK_PATHS=D:\leptonica\build\lib
set LEPTONICA_LINK_LIBS=leptonica-1.83.0
```
