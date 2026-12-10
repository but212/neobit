# Changelog

## [Unreleased]

### Changed

- **Macro Structure**: Deduplicated binary/assign operator and `fmt` trait impls in `neobit!` via `@impl_binop` and `@impl_fmt`, and qualified core trait impls with `::core::`.
- **Macro Codegen**: Simplified `all()` to `0 $(| ($flag_value))*`, standardized constructors (`empty()`, `union()`, `intersection()`, `difference()`, `symmetric_difference()`, `complement()`, `from_bits()`) on `from_bits_retain()`, delegated `insert()`/`toggle()`/`remove()` to `BitOrAssign`/`BitXorAssign`/`SubAssign` (and assign ops via `@impl_binop`), and added `#[inline(always)]` to `set()`.
- **Documentation**: Streamlined `README.md` and clarified `Macro Syntax Rules` (integer expressions; `Self` requires `.bits()`, multi-bit constants supported), `Debug` formatting (multi-bit constants decompose into single-bit flag names), and `is_all()` in `src/lib.rs` (exact match vs. `is_all_known()`).
- **Tests & Verification**: Consolidated `tests/basic_permissions.rs`, `tests/flags.rs`, and `tests/traits.rs` into `src/lib.rs` unit tests (keeping `tests/hygiene.rs`), and trimmed Kani proofs to 5 core harnesses.
- **CI & Config**: Unified CI into `.github/workflows/ci.yml` via `.github/actions/setup-rust`, modernized `.github/workflows/release.yml`, and simplified `deny.toml` and `Cargo.toml`.

### Removed

- **Examples**: Consolidated `examples/` to `c_ffi.rs`, `hardware_register.rs`, and `validation.rs`, removing redundant example files.
- **CI & Config**: Removed `.github/workflows/security.yml`, `.github/workflows/verification.yml`, `clippy.toml`, and `rustfmt.toml`.

## [1.1.0]

### Added

- **API Consistency**: Added `is_all_known()` to distinguish all defined flags set (ignoring unknown bits) from exact-match `is_all()`.
- **Macro Hygiene**: Moved internal flag registry into `Debug::fmt` as a local `let` binding, preventing constant name collisions and `Self` reference issues.
- **Build Infrastructure**: Added `build.rs` declaring custom `kani` cfg to resolve `unexpected_cfgs` warnings.
- **Formal Verification**: Added 19 Kani proof harnesses (`union`, `intersection`, `difference`, `complement`, `symmetric_difference`, `from_bits` soundness, `contains`, `is_all_known`, roundtrip, commutativity, De Morgan's laws) and `verification.yml` on `main` pushes.
- **Tests**: Added tests for `is_all_known()` and macro hygiene.

## [1.0.4]

### Changed

- **Documentation & Tests**: Emphasized `From<T>` (`.into()`) over `from_bits_retain()` across `src/lib.rs`, `README.md` (Quick Start and Type Conversion), C FFI example, and tests.

## [1.0.3] - 2026-01-06

### Fixed - 1.0.3

- Updated `rustfmt.toml` to replace deprecated `fn_args_layout` with `fn_params_layout`.
- Hardened `neobit!` macro to use fully qualified `::core::option::Option` paths, preventing shadowing issues.

## [1.0.2] - 2025-12-29

### Changed - 1.0.2

- Fixed markdown table formatting in operators section

## [1.0.1] - 2025-12-29

### Changed - 1.0.1

- Rewrote README

## [1.0.0] - 2025-12-29

### Added - 1.0.0

- Implemented `Ord` and `PartialOrd` for generated struct.
- Implemented `LowerHex`, `UpperHex`, `Octal` formatting traits.
- Added `from_bits_truncate()` method.

## [0.1.1] - 2025-12-28

### Added - 0.1.1

- Added 6 example files:
  - `network_protocol.rs`: TCP, HTTP, and protocol parsing flags
  - `const_operations.rs`: Compile-time flag operations
  - `hardware_register.rs`: Embedded GPIO, SPI, and DMA registers
  - `validation.rs`: `from_bits()` vs. `from_bits_retain()`
  - `composite_flags.rs`: Unix file permissions and composite flag patterns
  - `integer_types.rs`: `u8`–`u128` and signed integer types

## [0.1.0] - 2025-12-28

### Added - 0.1.0

- Initial release of `neobit` — zero-dependency, `no_std` bitflags library (`u8`–`u128`, `i8`–`i128`)
- `neobit!` macro with `all()`, readable `Debug` (`Flags(READ | WRITE)`), `const fn` ops (`union()`, `intersection()`, `difference()`, `symmetric_difference()`, `complement()`), `from_bits()`, `from_bits_retain()`, `empty()`, `bits()`, `is_empty()`, `is_all()`, `contains()`, `intersects()`, `insert()`, `remove()`, `toggle()`, `set()`
- Bitwise operators (`|`, `&`, `^`, `!`, `-` and `*Assign` variants) and traits (`Default`, `From<T>`, `Into<T>`, `Debug`, `Copy`, `Clone`, `Eq`, `PartialEq`, `Hash`, `BitOr`, `BitAnd`, `BitXor`, `Not`, `Sub`, and `*Assign`)
- Dual `Apache-2.0` / `MIT` license (`NOTICE`), `README.md` (with `bitflags` comparison and limitations), C FFI / permissions examples, tests, GitHub Actions CI, and config (`Cargo.toml`, `clippy.toml`, `rustfmt.toml`, `deny.toml`)
