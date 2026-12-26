# leptonica-sys

Rust FFI bindings to [Leptonica](http://www.leptonica.org/).

Types and functions generated from [allheaders.h](https://github.com/DanBloomberg/leptonica/blob/master/src/allheaders.h).

CI tests on Linux (Ubuntu x86_64, Ubuntu arm64, Arch Linux), macOS (arm64), Windows (x64 `vcpkg` dynamic and static), and FreeBSD 14.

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
brew install leptonica pkg-config llvm
BREW_PREFIX="$(brew --prefix)"
export PKG_CONFIG_PATH="$BREW_PREFIX/opt/leptonica/lib/pkgconfig"
export LLVM_CONFIG_PATH="$BREW_PREFIX/opt/llvm/bin/llvm-config"
export LIBCLANG_PATH="$BREW_PREFIX/opt/llvm/lib"
export BINDGEN_EXTRA_CLANG_ARGS="-I$BREW_PREFIX/include"
```

### FreeBSD

```bash
pkg install pkgconf llvm leptonica
```

If `clang-sys` cannot find `libclang.so`, set `LIBCLANG_PATH` to your installed LLVM `lib` directory (e.g. `/usr/local/llvm*/lib`).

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

If you prefer to compile Leptonica yourself (for example, when using `clang-cl.exe`), set `LEPTONICA_INCLUDE_PATH`, `LEPTONICA_LINK_PATHS`, and `LEPTONICA_LINK_LIBS`:

```cmd
set LEPTONICA_INCLUDE_PATH=D:\leptonica\build\include
set LEPTONICA_LINK_PATHS=D:\leptonica\build\lib
set LEPTONICA_LINK_LIBS=leptonica-1.83.0
```
