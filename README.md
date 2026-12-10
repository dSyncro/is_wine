<div align="center">

# is_wine

[![Crates.io](https://img.shields.io/crates/v/is_wine.svg)](https://crates.io/crates/is_wine)
[![Docs.rs](https://img.shields.io/docsrs/is_wine.svg)](https://docs.rs/is_wine)
[![Downloads](https://img.shields.io/crates/d/is_wine.svg)](https://crates.io/crates/is_wine)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://github.com/dSyncro/is_wine/blob/master/LICENSE)

A library to easily check if the current app is running under wine.

</div>

## 📖 Table of Contents

- [Dependencies and requirements](#-dependencies-and-requirements)
- [Getting started](#-getting-started)
- [Usage](#-usage)
- [API](#-api)
- [Acknowledgement](#-acknowledgement)
- [Side notes](#-side-notes)

## 📦 Dependencies and requirements

This library has no external nor prior dependency and can run under `no_std` environments.

## 🚀 Getting Started

Just add the library to your project

```bash
cargo add is_wine
```

Import it and that's it!

## 🧪 Usage

Here is an example usage of `is_wine`

```rust
use is_wine::{is_wine, is_wine_lax, try_is_wine, wine_version, wine_version_str};

let under_wine = is_wine(); // Returns true under wine, false elsewise, panics on failure.

let lax = is_wine_lax(); // Returns true under wine, false elsewise or on failure.

let result = try_is_wine(); // Returns a type-safe result.

if let Some(version) = wine_version_str() {
    let _ = version; // e.g. "wine-10.0"
}

if let Some(version) = wine_version() {
    let _ = version.to_str(); // zero-copy C string view
}
```

## 📚 API

| Function | Returns | Panics |
| --- | --- | --- |
| `is_wine()` | `bool` | yes, on detection failure |
| `is_wine_lax()` | `bool` | never |
| `try_is_wine()` | `IsWineResult<bool>` | never |
| `wine_version()` | `Option<&'static CStr>` | never |
| `wine_version_str()` | `Option<&'static str>` | never |

On failure, `try_is_wine()` returns `IsWineError` carrying the module name and win32 error code (`module()`, `win32_code()`).

Off Windows every function is a constant: `false`, `false`, `Ok(false)`, `None`, `None`.

## 🙏 Acknowledgement

After a rapid check on [crates.io](https://crates.io) I noticed there is a similar crate performing the same task:

- [winecheck](https://crates.io/crates/winecheck) (Rust)

If you find it useful please support it too!

## 📝 Side notes

Please keep in mind that at the moment this is a side project developed with no planned continuity nor schedule. Therefore _support, fixes and new features can not be guaranteed_.

As stated in the [LICENSE](https://github.com/dSyncro/is_wine/blob/master/LICENSE), _no contributor must be considered liable for the use of this project_.
