# neobit

[![Crates.io](https://img.shields.io/crates/v/neobit)](https://crates.io/crates/neobit)
[![Docs](https://docs.rs/neobit/badge.svg)](https://docs.rs/neobit)
[![CI](https://github.com/but212/neobit/actions/workflows/ci.yml/badge.svg)](https://github.com/but212/neobit/actions/workflows/ci.yml)
[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/but212/neobit)

A zero-dependency, `no_std` bitflags macro for systems programming — designed for hardware registers, network protocol flags, C FFI, embedded targets, and auditable security-sensitive code.

## Features

- **Zero dependencies** — pure Rust, `no_std` compatible
- **All integer types** — supports `u8`–`u128` and `i8`–`i128`
- **Readable `Debug` output** — formats as `Flags(READ | WRITE)` instead of `Flags { bits: 3 }`

## Installation

```sh
cargo add neobit
```

## Quick Start

```rust
use neobit::neobit;

neobit! {
    pub struct Permissions: u8 {
        const READ    = 0b001;
        const WRITE   = 0b010;
        const EXECUTE = 0b100;
    }
}

fn main() {
    let perms = Permissions::READ | Permissions::WRITE;

    assert!(perms.contains(Permissions::READ));
    assert!(!perms.contains(Permissions::EXECUTE));
    println!("{:?}", perms); // Permissions(READ | WRITE)

    assert!(Permissions::from_bits(0b011).is_some());
    assert!(Permissions::from_bits(0b1000).is_none());
}
```

## Core Semantics

`neobit!` generates a wrapper struct around an underlying integer `T` (`u8`–`u128`, `i8`–`i128`; add `#[repr(transparent)]` for C FFI). Every operation follows three invariants:

1. **All bits are preserved**: `From<T>`, `from_bits_retain()`, and all bitwise operations retain every bit, including unknown bits from hardware registers or C FFI.
2. **Pure bitwise algebra**: `!` (`complement()`) inverts all bits of `T` (two's complement on signed types). To invert or clear within defined flags only, use `Self::all() - x` (`difference()`).
3. **Explicit boundary filtering**: Validation (`from_bits()`), truncation (`from_bits_truncate()`), and exact-match checks (`is_all()`) are explicit operations against `Self::all()`.

```rust
neobit! {
    pub struct Flags: u8 {
        const A = 0b0001;
        const B = 0b0010;
    }
}

// Raw hardware/FFI value with unknown upper bits (0b1111_0000)
let raw: Flags = 0b1111_0011.into();
assert!(!raw.is_all());      // Exact match with all() -> false
assert!(raw.is_all_known()); // contains(Flags::all()) -> true
```

## Usage

### Defining Flags

Flag expressions inside `neobit!` must evaluate to the raw integer type `T`. Multi-bit values and integer bitwise expressions (e.g. `0b011 << 3`) work directly; expressions returning `Self` require `.bits()`, or can be placed in an `impl` block:

```rust
neobit! {
    pub struct Flags: u8 {
        const A  = 0b001;
        const B  = 0b010;
        const AB = Self::A.union(Self::B).bits();
    }
}

impl Flags {
    pub const AB_ALT: Self = Self::A.union(Self::B);
}
```

### Debug Output

`Debug` decomposes values into single-bit flag names (multi-bit constants display as overlapping single-bit names, e.g. `SpiControl(BR_4 | BR_8)`), falling back to hexadecimal for unknown bits:

```rust
println!("{:?}", Permissions::READ);                      // Permissions(READ)
println!("{:?}", Permissions::READ | Permissions::WRITE); // Permissions(READ | WRITE)
println!("{:?}", Permissions::all());                     // Permissions(READ | WRITE | EXECUTE)
println!("{:?}", Permissions::empty());                   // Permissions(empty)
println!("{:?}", Permissions::from(0x80));                // Permissions(0x80)
```

## API Reference

### Construction & Conversion

```rust
let flags: Flags = 0x1234.into();
let flags = Flags::from(0x1234);
let bits: u16 = flags.into();

Flags::empty()                  // 0
Flags::all()                    // Bitwise OR of all defined flags
Flags::from_bits(bits)          // Some(f) iff (bits & !all) == 0
Flags::from_bits_truncate(bits) // Flags::from(bits) & Flags::all()
Flags::from_bits_retain(bits)   // const fn From<T>
```

### Queries & Mutation

```rust
flags.contains(other)           // (flags & other) == other
flags.intersects(other)         // !(flags & other).is_empty()
flags.is_empty()                // flags == Flags::empty()
flags.is_all()                  // flags == Flags::all()
flags.is_all_known()            // flags.contains(Flags::all())
flags.bits()                    // Raw underlying integer (const fn)

flags.insert(other)
flags.remove(other)
flags.toggle(other)
flags.set(other, condition)     // insert if condition else remove
```

### Operators & `const fn` Equivalents

All operators have `*Assign` variants (`|=`, `&=`, etc.) and `const fn` counterparts (since Rust operator traits are not `const`):

| Operator | Meaning | `const fn` equivalent |
| --- | --- | --- |
| `\|` | Union | `union()` |
| `&` | Intersection | `intersection()` |
| `^` | Symmetric difference | `symmetric_difference()` |
| `!` | Pure bitwise complement | `complement()` |
| `-` | Difference (`a & !b`) | `difference()` |

## Examples

Runnable demonstrations in `examples/` (`cargo run --example <example_name>`):

- `validation.rs` — input validation and integer conversion
- `c_ffi.rs` — C FFI integration and hardware registers
- `hardware_register.rs` — hardware register manipulation

## Minimum Supported Rust Version (MSRV)

Rust 1.56 or later.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
