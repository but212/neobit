# neobit

[![Crates.io](https://img.shields.io/crates/v/neobit)](https://crates.io/crates/neobit)
[![Docs](https://docs.rs/neobit/badge.svg)](https://docs.rs/neobit)
[![Verification](https://github.com/but212/neobit/actions/workflows/verification.yml/badge.svg)](https://github.com/but212/neobit/actions/workflows/verification.yml)
[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/but212/neobit)

A zero-dependency, bitflags macro for systems programming. Designed for `no_std` environments.

## Why neobit?

Bit operations are simple. The library should be too.

neobit provides union, intersection, difference, complement, and membership testing. Nothing more, nothing less.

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

    println!("{:?}", perms);  // Permissions(READ | WRITE)
    
    // From trait - from raw bits
    let from_raw: Permissions = 0b111.into();
    assert!(from_raw.is_all());
    
    // All defined flags
    let all = Permissions::all();
    
    // Bit validation (returns Option)
    let valid = Permissions::from_bits(0b011);    // Some(...)
    let invalid = Permissions::from_bits(0b1000); // None
}
```

## Features

- **Zero dependencies** - Pure Rust, nothing else
- **`no_std` compatible** - Works in embedded environments
- **All integer types** - `u8`-`u128` and `i8`-`i128`
- **Readable debug output** - `Flags(READ | WRITE)` instead of `Flags { bits: 3 }`
- **`const fn` operations** - Use in const contexts
- **Pure bitwise complement** - `!flags` inverts all bits, not just known flags

## Use Cases

- Hardware register manipulation
- Network protocol flags  
- System call flags (C FFI)
- Embedded systems (`no_std`)
- Security-sensitive projects requiring easy code audit

## Core Model & Invariants

`neobit!` generates a wrapper struct around an underlying integer `T` (`u8`–`u128`, `i8`–`i128`; add `#[repr(transparent)]` for C FFI). Every operation follows three rules:

1. **All bits are preserved**: `From<T>` (and `from_bits_retain`) and all bitwise operations retain every bit, including unknown bits from hardware registers or C FFI.
2. **Pure bitwise algebra**: `!` (`complement()`) inverts all bits of `T` (two's complement on signed types). To invert or clear within defined flags only, use `Self::all() - x` (`difference()`).
3. **Explicit boundary filtering**: Validation (`from_bits`), truncation (`from_bits_truncate`), and exact-match checks (`is_all`) are explicit operations against `Self::all()`.

```rust
neobit! {
    pub struct Flags: u8 {
        const A = 0b0001;
        const B = 0b0010;
    }
}

// Raw hardware/FFI value with unknown upper bits (0b1111_0000)
let raw: Flags = 0b1111_0011.into();
assert!(!raw.is_all());              // Exact match with all() -> false
assert!(raw.is_all_known());         // Equivalent to raw.contains(Flags::all()) -> true

// Pure bitwise NOT vs defined-flag complement
let comp = !Flags::A;                // 0b1111_1110 (all bits of T inverted; on i8: -2)
let masked = Flags::all() - Flags::A; // 0b0000_0010 (safe across unsigned & signed)
```

## Macro Syntax Rules

Flag expressions inside `neobit!` must evaluate to the raw integer type `T`. Multi-bit values and integer bitwise expressions (e.g. `0b011 << 3`) work directly; expressions returning `Self` need `.bits()`, or can be placed in an `impl` block:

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

## API Overview

### Construction & Conversion

```rust
// Zero-cost raw conversion (preserves all bits; identical to from_bits_retain)
let flags: Flags = 0x1234.into();
let flags = Flags::from(0x1234);
let bits: u16 = flags.into();        // Also flags.bits() in const contexts

// Boundary-checked & constant constructors
Flags::empty()                       // 0
Flags::all()                         // Bitwise OR of all defined flags
Flags::from_bits(bits)               // Some(f) iff (bits & !all) == 0
Flags::from_bits_truncate(bits)      // Flags::from(bits) & Flags::all()
Flags::from_bits_retain(bits)        // const fn equivalent of Flags::from(bits)
```

### Queries & Mutation

```rust
flags.contains(other)                // (flags & other) == other
flags.intersects(other)              // !(flags & other).is_empty()
flags.is_empty()                     // flags == Flags::empty()
flags.is_all()                       // flags == Flags::all()
flags.is_all_known()                 // flags.contains(Flags::all())
flags.bits()                         // Raw underlying integer

flags.insert(other)                  // *flags |= other
flags.remove(other)                  // *flags &= !other
flags.toggle(other)                  // *flags ^= other
flags.set(other, condition)          // insert if condition else remove
```

### Operators & `const fn` Equivalents

All operators have `*Assign` variants (`|=`, `&=`, etc.) and `const fn` counterparts (since Rust operator traits are not `const`):

| Operator | Meaning | `const fn` equivalent |
| ---------- | --------- | --------------------- |
| `\|` | Union | `union()` |
| `&` | Intersection | `intersection()` |
| `^` | Symmetric difference | `symmetric_difference()` |
| `!` | Pure bitwise complement | `complement()` |
| `-` | Difference (`a & !b`) | `difference()` |

```rust
const MASK: Flags = Flags::A.union(Flags::B);
const ALL: Flags = Flags::all();
```

## C FFI Example

```rust
use neobit::neobit;

neobit! {
    #[repr(transparent)]
    pub struct RegisterFlags: u32 {
        const READY    = 0x01;
        const ERROR    = 0x02;
        const BUSY     = 0x04;
        const DATA_RDY = 0x08;
    }
}

fn read_status() -> RegisterFlags {
    read_register().into()
}

fn set_ready_flag() {
    let updated = read_status() | RegisterFlags::READY;
    write_register(updated.bits());
}
// See examples/c_ffi.rs for a complete runnable example
```

## Debug Output

`Debug` decomposes values into single-bit flag names (multi-bit constants display as overlapping single-bit names, e.g. `SpiControl(BR_4 | BR_8)`), falling back to hex for unknown bits:

```rust
println!("{:?}", Flags::READ);                    // Flags(READ)
println!("{:?}", Flags::READ | Flags::WRITE);     // Flags(READ | WRITE)
println!("{:?}", Flags::all());                   // Flags(READ | WRITE | EXECUTE)
println!("{:?}", Flags::empty());                 // Flags(empty)
println!("{:?}", Flags::from(0x80));              // Flags(0x80)
```

## Examples

Check out the `examples/` directory for comprehensive demonstrations:

### Getting Started

- `quick_start.rs` - Basic usage with file permissions

### Core Features

- `validation.rs` - Input validation and integer conversion patterns
- `operators_and_methods.rs` - All available operations and `complement()` behavior
- `const_operations.rs` - Using flags and composite constants in const contexts
- `integer_types.rs` - All supported integer types (u8-u128, i8-i128)

### Advanced Usage

- `limitations.rs` - Macro limitations and workarounds

### Real-World Scenarios

- `c_ffi.rs` - C FFI integration and hardware register example
- `hardware_register.rs` - Hardware register manipulation
- `network_protocol.rs` - Network protocol flags

Run them with:

```bash
cargo run --example <example_name>
```

## Minimum Rust Version

Rust 1.56 or later.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
