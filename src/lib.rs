//! # neobit
//!
//! Zero-dependency, lightweight bitflags with readable debug output.
//!
//! ## Quick Start
//!
//! ```rust
//! use neobit::neobit;
//!
//! neobit! {
//!     /// File permissions
//!     pub struct Permissions: u8 {
//!         const READ    = 0b001;
//!         const WRITE   = 0b010;
//!         const EXECUTE = 0b100;
//!     }
//! }
//!
//! let perms = Permissions::READ | Permissions::WRITE;
//! assert!(perms.contains(Permissions::READ));
//! println!("{:?}", perms);  // Permissions(READ | WRITE)
//!
//! // From trait - from raw bits
//! let from_raw: Permissions = 0b111.into();
//! assert!(from_raw.is_all());
//!
//! // Get all flags
//! let all = Permissions::all();
//! assert!(all.contains(Permissions::READ | Permissions::WRITE | Permissions::EXECUTE));
//!
//! // Validate bits (returns Option)
//! let valid = Permissions::from_bits(0b011);
//! assert!(valid.is_some());
//! let invalid = Permissions::from_bits(0b1000);
//! assert!(invalid.is_none());
//! ```
//!
//! ## Design Philosophy
//!
//! **Flexible Bit Validation**: neobit provides both validated and unchecked bit operations.
//! - `from_bits()` validates bits and returns `Option<Self>`
//! - `from_bits_retain()` preserves all bits without validation
//! - `From<T>` trait is implemented for seamless conversion (uses `from_bits_retain`)
//!
//! ```rust
//! # use neobit::neobit;
//! # neobit! { pub struct Flags: u32 { const A = 1; } }
//! // Hardware-friendly: just use .into() or From::from()
//! let flags_into: Flags = 0x1234_ABCD.into();  // All bits preserved
//! let flags_from = Flags::from(0x1234_ABCD);   // Same as above
//! ```
//!
//! This preserves all bit information when needed, which is essential for:
//! - C FFI bindings
//! - Protocol parsing
//! - Hardware register access
//!
//! ## Signed Types Warning
//!
//! Signed integer types are supported for ABI compatibility, but be careful
//! with the `!` (complement) operator - it follows Rust's two's complement
//! semantics which may produce unexpected results.

#![no_std]
#[cfg(test)]
extern crate std;

/// Defines a bitflags struct with the specified flags.
///
/// # Example
///
/// ```rust
/// use neobit::neobit;
///
/// neobit! {
///     pub struct Flags: u8 {
///         const A = 0b0001;
///         const B = 0b0010;
///         const C = 0b0100;
///     }
/// }
///
/// let flags = Flags::A | Flags::B;
/// let all = Flags::all();
/// assert!(all.contains(flags));
/// ```
#[macro_export]
macro_rules! neobit {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident: $int_ty:ty {
            $(
                $(#[$const_meta:meta])*
                const $flag_name:ident = $flag_value:expr;
            )*
        }
    ) => {
        $(#[$meta])*
        #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
        $vis struct $name {
            bits: $int_ty,
        }

        impl $name {
            $(
                $(#[$const_meta])*
                pub const $flag_name: Self = Self { bits: $flag_value };
            )*


            /// Creates an empty flags value (all bits unset).
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; } }
            /// let flags = Flags::empty();
            /// assert!(flags.is_empty());
            /// ```
            #[inline(always)]
            pub const fn empty() -> Self {
                Self::from_bits_retain(0)
            }

            /// Creates a flags value from raw bits if all bits are valid.
            ///
            /// Returns `None` if any bits are set that don't correspond to a defined flag.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// assert!(Flags::from_bits(0b11).is_some());
            /// assert!(Flags::from_bits(0b100).is_none());
            /// ```
            #[inline(always)]
            pub const fn from_bits(bits: $int_ty) -> ::core::option::Option<Self> {
                let flags = Self::from_bits_retain(bits);
                if Self::all().contains(flags) {
                    ::core::option::Option::Some(flags)
                } else {
                    ::core::option::Option::None
                }
            }

            /// Creates a flags value from raw bits, truncating any unknown bits.
            ///
            /// This is equivalent to `from_bits_retain(bits & Self::all().bits())`.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; } }
            /// let flags = Flags::from_bits_truncate(0b101); // 0b101 & 0b001 = 0b001
            /// assert_eq!(flags, Flags::A);
            /// ```
            #[inline(always)]
            pub const fn from_bits_truncate(bits: $int_ty) -> Self {
                Self::from_bits_retain(bits & Self::all().bits())
            }


            /// Creates a flags value from raw bits, retaining all bits.
            ///
            /// This does not validate the bits - unknown bits are preserved.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; } }
            /// let flags = Flags::from_bits_retain(0xFF);
            /// assert_eq!(flags.bits(), 0xFF);
            /// ```
            #[inline(always)]
            pub const fn from_bits_retain(bits: $int_ty) -> Self {
                Self { bits }
            }

            /// Returns the raw bit value.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// let flags = Flags::A | Flags::B;
            /// assert_eq!(flags.bits(), 0b11);
            /// ```
            #[inline(always)]
            pub const fn bits(self) -> $int_ty {
                self.bits
            }

            /// Sets or removes the specified flags based on a boolean condition.
            ///
            /// If `condition` is `true`, the flags in `other` are inserted.
            /// If `condition` is `false`, the flags in `other` are removed.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// let mut flags = Flags::A;
            /// flags.set(Flags::B, true);
            /// assert_eq!(flags, Flags::A | Flags::B);
            /// flags.set(Flags::A, false);
            /// assert_eq!(flags, Flags::B);
            /// ```
            #[inline(always)]
            pub fn set(&mut self, other: Self, condition: bool) {
                let m = (condition as $int_ty).wrapping_neg();
                self.bits = (self.bits & !other.bits) | (other.bits & m);
            }

            /// Returns the union of two flags (OR).
            ///
            /// This is the `const fn` equivalent of the `|` operator.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// const AB: Flags = Flags::A.union(Flags::B);
            /// assert_eq!(AB.bits(), 0b11);
            /// ```
            #[inline(always)]
            pub const fn union(self, other: Self) -> Self {
                Self::from_bits_retain(self.bits | other.bits)
            }

            /// Returns the intersection of two flags (AND).
            ///
            /// This is the `const fn` equivalent of the `&` operator.
            #[inline(always)]
            pub const fn intersection(self, other: Self) -> Self {
                Self::from_bits_retain(self.bits & other.bits)
            }

            /// Returns the difference of two flags (self AND NOT other).
            ///
            /// This is the `const fn` equivalent of the `-` operator.
            #[inline(always)]
            pub const fn difference(self, other: Self) -> Self {
                self.intersection(other.complement())
            }

            /// Returns the symmetric difference of two flags (XOR).
            ///
            /// This is the `const fn` equivalent of the `^` operator.
            #[inline(always)]
            pub const fn symmetric_difference(self, other: Self) -> Self {
                Self::from_bits_retain(self.bits ^ other.bits)
            }

            /// Returns the bitwise complement (NOT).
            ///
            /// This is the `const fn` equivalent of the `!` operator.
            ///
            /// # Semantic Difference from bitflags
            ///
            /// **neobit**: Returns the pure bitwise complement (all bits inverted).
            /// **bitflags**: Returns the complement of defined flags only (masked with ALL).
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 0b01; const B = 0b10; } }
            /// let flags = Flags::A;  // 0b01
            /// let complement = flags.complement();  // neobit: !0b01 = 0b11111110
            /// // bitflags would return: !0b01 & 0b11 = 0b10 (only defined flags)
            /// ```
            ///
            /// # Warning
            ///
            /// For signed integer types, this follows Rust's two's complement
            /// semantics which may produce unexpected results.
            #[inline(always)]
            pub const fn complement(self) -> Self {
                Self::from_bits_retain(!self.bits)
            }

            /// Returns the union of all defined flags.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// let all = Flags::all();
            /// assert!(all.contains(Flags::A));
            /// assert!(all.contains(Flags::B));
            /// ```
            #[inline(always)]
            pub const fn all() -> Self {
                Self::from_bits_retain(0 $(| ($flag_value))*)
            }

            /// Returns `true` if no flags are set.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; } }
            /// assert!(Flags::empty().is_empty());
            /// assert!(!Flags::A.is_empty());
            /// ```
            #[inline(always)]
            pub const fn is_empty(self) -> bool {
                self.bits == 0
            }

            /// Returns `true` if all defined flags are set and there are no unknown bits.
            ///
            /// To ignore unknown bits, use [`is_all_known`](Self::is_all_known).
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// assert!(Flags::all().is_all());
            /// assert!(!(Flags::A).is_all());
            /// ```
            #[inline(always)]
            pub const fn is_all(self) -> bool {
                self.bits == Self::all().bits
            }

            /// Returns `true` if all defined flags are set, ignoring any unknown bits.
            ///
            /// This is useful when working with raw bits that may contain unknown information.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// let flags = Flags::from_bits_retain(0b111); // A (1) and B (2) are set, plus unknown (4)
            /// assert!(flags.is_all_known());
            /// assert!(!flags.is_all()); // is_all() fails because of the unknown bit
            /// ```
            #[inline(always)]
            pub const fn is_all_known(self) -> bool {
                self.contains(Self::all())
            }

            /// Returns `true` if all flags in `other` are contained in `self`.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// let ab = Flags::A | Flags::B;
            /// assert!(ab.contains(Flags::A));
            /// assert!(ab.contains(Flags::A | Flags::B));
            /// assert!(!Flags::A.contains(Flags::B));
            /// ```
            #[inline(always)]
            pub const fn contains(self, other: Self) -> bool {
                self.intersection(other).bits == other.bits
            }

            /// Returns `true` if any flags in `other` are contained in `self`.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; const C = 4; } }
            /// let ab = Flags::A | Flags::B;
            /// assert!(ab.intersects(Flags::A));
            /// assert!(ab.intersects(Flags::B | Flags::C));
            /// assert!(!ab.intersects(Flags::C));
            /// ```
            #[inline(always)]
            pub const fn intersects(self, other: Self) -> bool {
                !self.intersection(other).is_empty()
            }

            /// Inserts the flags in `other` into `self`.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// let mut flags = Flags::A;
            /// flags.insert(Flags::B);
            /// assert_eq!(flags, Flags::A | Flags::B);
            /// ```
            #[inline(always)]
            pub fn insert(&mut self, other: Self) {
                *self |= other;
            }

            /// Removes the flags in `other` from `self`.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// let mut flags = Flags::A | Flags::B;
            /// flags.remove(Flags::A);
            /// assert_eq!(flags, Flags::B);
            /// ```
            #[inline(always)]
            pub fn remove(&mut self, other: Self) {
                *self -= other;
            }

            /// Toggles the flags in `other` in `self`.
            ///
            /// # Example
            ///
            /// ```rust
            /// # use neobit::neobit;
            /// # neobit! { pub struct Flags: u8 { const A = 1; const B = 2; } }
            /// let mut flags = Flags::A;
            /// flags.toggle(Flags::B);
            /// assert_eq!(flags, Flags::A | Flags::B);
            /// flags.toggle(Flags::A);
            /// assert_eq!(flags, Flags::B);
            /// ```
            #[inline(always)]
            pub fn toggle(&mut self, other: Self) {
                *self ^= other;
            }
        }

        impl ::core::default::Default for $name {
            #[inline(always)]
            fn default() -> Self {
                Self::empty()
            }
        }

        impl ::core::convert::From<$int_ty> for $name {
            #[inline(always)]
            fn from(bits: $int_ty) -> Self {
                Self::from_bits_retain(bits)
            }
        }

        impl ::core::convert::From<$name> for $int_ty {
            #[inline(always)]
            fn from(flags: $name) -> $int_ty {
                flags.bits()
            }
        }

        $crate::neobit!(@impl_binop $name, BitOr, bitor, BitOrAssign, bitor_assign, union);
        $crate::neobit!(@impl_binop $name, BitAnd, bitand, BitAndAssign, bitand_assign, intersection);
        $crate::neobit!(@impl_binop $name, BitXor, bitxor, BitXorAssign, bitxor_assign, symmetric_difference);
        $crate::neobit!(@impl_binop $name, Sub, sub, SubAssign, sub_assign, difference);

        impl ::core::ops::Not for $name {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self {
                self.complement()
            }
        }

        impl ::core::fmt::Debug for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::write!(f, "{}(", stringify!($name))?;

                let flags_registry: &[(&str, $int_ty)] = &[
                    $((stringify!($flag_name), $flag_value),)*
                ];

                let mut bits = self.bits;
                let mut first = true;

                for &(name, value) in flags_registry {
                    let is_single_bit: bool = value != 0 && (value & (value.wrapping_sub(1))) == 0;
                    if is_single_bit && (bits & value) == value {
                        if !first {
                            ::core::write!(f, " | ")?;
                        }
                        ::core::write!(f, "{}", name)?;
                        bits &= !value;
                        first = false;
                    }
                }

                // Output remaining unknown bits as hex
                if bits != 0 {
                    if !first {
                        ::core::write!(f, " | ")?;
                    }
                    ::core::write!(f, "{:#x}", bits)?;
                    first = false;
                }

                // Empty case
                if first {
                    ::core::write!(f, "empty")?;
                }

                ::core::write!(f, ")")
            }
        }

        $crate::neobit!(@impl_fmt $name, Binary, LowerHex, UpperHex, Octal);
    };

    (@impl_binop $name:ident, $trait:ident, $fn_name:ident, $assign_trait:ident, $assign_fn:ident, $delegate:ident) => {
        impl ::core::ops::$trait for $name {
            type Output = Self;
            #[inline(always)]
            fn $fn_name(self, rhs: Self) -> Self {
                self.$delegate(rhs)
            }
        }

        impl ::core::ops::$assign_trait for $name {
            #[inline(always)]
            fn $assign_fn(&mut self, rhs: Self) {
                *self = self.$delegate(rhs);
            }
        }
    };

    (@impl_fmt $name:ident, $($trait:ident),+ $(,)?) => {
        $(
            impl ::core::fmt::$trait for $name {
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::core::fmt::$trait::fmt(&self.bits, f)
                }
            }
        )+
    };
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani formal verification proofs for neobit.
    //!
    //! Verifies non-trivial validation boundaries, branchless `set` bit-preservation,
    //! and the representation isomorphism between `TestFlags` and `u8`.

    // Test flags for verification
    neobit! {
        /// Flags used for Kani verification proofs
        pub struct TestFlags: u8 {
            const A = 0b0001;
            const B = 0b0010;
            const C = 0b0100;
            const D = 0b1000;
        }
    }

    /// Verify the representation homomorphism between `TestFlags` and `u8`
    /// across basis and derived Boolean algebra operations.
    #[kani::proof]
    fn proof_boolean_algebra_basis() {
        let a: u8 = kani::any();
        let b: u8 = kani::any();
        let fa = TestFlags::from_bits_retain(a);
        let fb = TestFlags::from_bits_retain(b);

        assert_eq!(fa.union(fb).bits(), a | b);
        assert_eq!(fa.intersection(fb).bits(), a & b);
        assert_eq!(fa.complement().bits(), !a);
        assert_eq!(fa.difference(fb).bits(), a & !b);
        assert_eq!(fa.symmetric_difference(fb).bits(), a ^ b);
        assert_eq!(fa.contains(fb), (a & b) == b);
        assert_eq!(fa.intersects(fb), (a & b) != 0);
        assert_eq!(fa.is_empty(), a == 0);
        assert_eq!(fa.is_all(), a == TestFlags::all().bits());
        assert_eq!(
            fa.is_all_known(),
            (a & TestFlags::all().bits()) == TestFlags::all().bits()
        );
    }

    /// Verify that from_bits correctly validates bit combinations.
    ///
    /// Property: from_bits returns Some if and only if all bits are within defined flags.
    #[kani::proof]
    fn proof_from_bits_soundness() {
        let bits: u8 = kani::any();
        let all_flags = TestFlags::all().bits();

        let result = TestFlags::from_bits(bits);

        if (bits & !all_flags) == 0 {
            assert!(result.is_some());
            assert_eq!(result.unwrap().bits(), bits);
        } else {
            assert!(result.is_none());
        }

        kani::cover!(result.is_some(), "from_bits returns Some for valid bits");
        kani::cover!(result.is_none(), "from_bits returns None for invalid bits");
    }

    /// Verify that from_bits_truncate always produces valid flags.
    ///
    /// Property: The result only contains bits that are in all().
    #[kani::proof]
    fn proof_from_bits_truncate_soundness() {
        let bits: u8 = kani::any();
        let all_flags = TestFlags::all().bits();

        let result = TestFlags::from_bits_truncate(bits);

        assert_eq!(result.bits(), bits & all_flags);
        assert!(TestFlags::from_bits(result.bits()).is_some());
    }

    /// Verify that branchless `set` updates target bits and preserves unrelated bits.
    #[kani::proof]
    fn proof_set_no_panic() {
        let initial: u8 = kani::any();
        let other: u8 = kani::any();
        let condition: bool = kani::any();

        let mut flags = TestFlags::from_bits_retain(initial);
        let other_flags = TestFlags::from_bits_retain(other);

        flags.set(other_flags, condition);

        assert_eq!(flags.bits() & !other, initial & !other);
        if condition {
            assert_eq!(flags.bits() & other, other);
        } else {
            assert_eq!(flags.bits() & other, 0);
        }
    }

    /// Verify that From<u8> and From<TestFlags> are inverses.
    ///
    /// Property: Converting from u8 to Flags and back always preserves the value.
    #[kani::proof]
    fn proof_roundtrip_conversion() {
        let bits: u8 = kani::any();

        let flags: TestFlags = bits.into();
        let result: u8 = flags.into();

        assert_eq!(result, bits);
    }
}

#[cfg(test)]
mod tests {
    use std::format;

    neobit! {
        pub struct Permissions: u8 {
            const READ    = 0b001;
            const WRITE   = 0b010;
            const EXECUTE = 0b100;
        }
    }

    #[test]
    fn test_creation() {
        let flags = Permissions::READ;
        assert_eq!(flags.bits(), 0b001);

        let flags = Permissions::empty();
        assert!(flags.is_empty());

        let all = Permissions::all();
        assert_eq!(all.bits(), 0b111);
        assert!(all.contains(Permissions::READ));
        assert!(all.contains(Permissions::WRITE));
        assert!(all.contains(Permissions::EXECUTE));
    }

    #[test]
    fn test_from_bits() {
        let flags = Permissions::from_bits(0b111);
        assert_eq!(flags.expect("Invalid bits").bits(), 0b111);

        let invalid = Permissions::from_bits(0xFF);
        assert!(invalid.is_none());
    }

    #[test]
    fn test_operators() {
        let rw = Permissions::READ | Permissions::WRITE;
        assert_eq!(rw.bits(), 0b011);

        let r = rw & Permissions::READ;
        assert_eq!(r, Permissions::READ);

        let x = Permissions::READ ^ Permissions::READ.union(Permissions::WRITE);
        assert_eq!(x, Permissions::WRITE);

        let w = Permissions::READ.union(Permissions::WRITE) - Permissions::READ;
        assert_eq!(w, Permissions::WRITE);

        let not_read = !Permissions::READ;
        assert_eq!(not_read.bits(), !0b001u8);
    }

    #[test]
    fn test_set() {
        let mut flags = Permissions::empty();
        flags.set(Permissions::READ, true);
        assert_eq!(flags.bits(), 0b001);
        flags.set(Permissions::WRITE, true);
        assert_eq!(flags.bits(), 0b011);
        flags.set(Permissions::READ, false);
        assert_eq!(flags.bits(), 0b010);
    }

    #[test]
    fn test_assign_operators() {
        let mut flags = Permissions::READ;

        flags |= Permissions::WRITE;
        assert_eq!(flags, Permissions::READ.union(Permissions::WRITE));

        flags &= Permissions::READ;
        assert_eq!(flags, Permissions::READ);

        flags ^= Permissions::WRITE;
        assert_eq!(flags, Permissions::READ.union(Permissions::WRITE));

        flags -= Permissions::WRITE;
        assert_eq!(flags, Permissions::READ);
    }

    #[test]
    fn test_contains() {
        let all = Permissions::all();
        let rw = Permissions::READ.union(Permissions::WRITE);

        assert!(all.contains(Permissions::READ));
        assert!(all.contains(Permissions::WRITE));
        assert!(all.contains(Permissions::EXECUTE));
        assert!(all.contains(rw));
        assert!(all.contains(Permissions::all()));

        assert!(rw.contains(Permissions::READ));
        assert!(rw.contains(Permissions::WRITE));
        assert!(!rw.contains(Permissions::EXECUTE));
        assert!(!rw.contains(Permissions::all()));
    }

    #[test]
    fn test_intersects() {
        let rw = Permissions::READ.union(Permissions::WRITE);
        let all = Permissions::all();

        assert!(rw.intersects(Permissions::READ));
        assert!(rw.intersects(Permissions::WRITE));
        assert!(!rw.intersects(Permissions::EXECUTE));
        assert!(rw.intersects(all));

        assert!(all.intersects(Permissions::READ));
        assert!(all.intersects(Permissions::WRITE));
        assert!(all.intersects(Permissions::EXECUTE));
        assert!(all.intersects(rw));
    }

    #[test]
    fn test_insert_remove_toggle() {
        let mut flags = Permissions::READ;

        flags.insert(Permissions::WRITE);
        assert_eq!(flags, Permissions::READ.union(Permissions::WRITE));

        flags.remove(Permissions::READ);
        assert_eq!(flags, Permissions::WRITE);

        flags.toggle(Permissions::READ);
        assert_eq!(flags, Permissions::READ.union(Permissions::WRITE));

        flags.toggle(Permissions::READ);
        assert_eq!(flags, Permissions::WRITE);
    }

    #[test]
    fn test_default() {
        let flags: Permissions = Default::default();
        assert!(flags.is_empty());
    }

    #[test]
    fn test_is_all() {
        let all = Permissions::all();
        assert!(all.is_all());
        assert!(!Permissions::READ.is_all());
    }

    #[test]
    fn test_copy_trait() {
        let a = Permissions::READ | Permissions::WRITE;
        let b = a;
        assert_eq!(a, b);
        assert!(a.contains(Permissions::READ));
    }

    #[test]
    #[allow(clippy::clone_on_copy)]
    fn test_clone_trait() {
        let a = Permissions::all();
        let b = a.clone();
        assert_eq!(a, b);
        assert!(b.contains(Permissions::READ));
        assert!(b.contains(Permissions::WRITE));
        assert!(b.contains(Permissions::EXECUTE));
    }

    #[test]
    fn test_eq_and_partial_eq_trait() {
        let a = Permissions::READ | Permissions::WRITE;
        let b = Permissions::WRITE | Permissions::READ;
        let c = Permissions::READ;

        assert_eq!(a, b);
        assert_eq!(b, a);
        assert_ne!(a, c);
        assert_eq!(a, a);
        assert_eq!(Permissions::empty(), Permissions::empty());
        assert_eq!(Permissions::all(), Permissions::all());

        let with_unknown_a: Permissions = 0b1011.into();
        let with_unknown_b: Permissions = 0b1011.into();
        let known = Permissions::READ | Permissions::WRITE;
        assert_eq!(with_unknown_a, with_unknown_b);
        assert_ne!(known, with_unknown_a);
        assert_ne!(Permissions::all(), Permissions::from(0b1111));
    }

    #[test]
    fn test_ord_trait() {
        let flags = [
            Permissions::empty(),
            Permissions::READ,
            Permissions::WRITE,
            Permissions::READ | Permissions::WRITE,
            Permissions::EXECUTE,
            Permissions::READ | Permissions::EXECUTE,
            Permissions::WRITE | Permissions::EXECUTE,
            Permissions::all(),
        ];

        for w in flags.windows(2) {
            assert!(w[0] < w[1]);
            assert!(w[0] <= w[0]);
            assert!(w[1] >= w[1]);
        }
    }

    #[test]
    fn test_hash_trait() {
        use std::collections::HashSet;

        let a = Permissions::READ | Permissions::WRITE;
        let b = Permissions::WRITE | Permissions::READ;
        let c = Permissions::READ;

        assert_eq!(calc_hash(&a), calc_hash(&b));
        assert_ne!(calc_hash(&a), calc_hash(&c));

        let mut set = HashSet::new();
        set.insert(Permissions::READ);
        set.insert(Permissions::WRITE);
        set.insert(Permissions::READ | Permissions::WRITE);
        set.insert(Permissions::EXECUTE);

        assert!(set.contains(&Permissions::READ));
        assert!(set.contains(&Permissions::WRITE));
        assert!(set.contains(&(Permissions::READ | Permissions::WRITE)));
        assert!(set.contains(&Permissions::EXECUTE));

        let size_before = set.len();
        set.insert(Permissions::READ);
        assert_eq!(size_before, set.len());

        // Unknown bits participate in Hash equality
        let unk_a: Permissions = 0b1000_0101.into();
        let unk_b: Permissions = 0b1000_0101.into();
        let known = Permissions::READ | Permissions::EXECUTE;
        assert_eq!(calc_hash(&unk_a), calc_hash(&unk_b));
        assert_ne!(calc_hash(&unk_a), calc_hash(&known));

        let mut unk_set = HashSet::new();
        unk_set.insert(Permissions::from(0xFF));
        unk_set.insert(Permissions::from(0xFF));
        assert_eq!(unk_set.len(), 1);

        unk_set.insert(Permissions::from(0xFE));
        assert_eq!(unk_set.len(), 2);
    }

    fn calc_hash<T: std::hash::Hash>(item: &T) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::Hasher;

        let mut hasher = DefaultHasher::new();
        item.hash(&mut hasher);
        hasher.finish()
    }

    neobit! {
        pub struct Flags8: u8 {
            const A = 0b0001;
            const B = 0b0010;
            const C = 0b0100;
            const D = 0b1000;
        }
    }

    neobit! {
        pub struct Flags16: u16 {
            const A = 0x0001;
            const B = 0x0100;
        }
    }

    neobit! {
        pub struct EmptyFlags: u16 {}
    }

    neobit! {
        pub struct Flags32: u32 {
            const A = 1 << 0;
            const B = 1 << 1;
            const C = 1 << 2;
            const D = 1 << 3;
            const AB = Self::A.union(Self::B).bits();
            const CD = Self::C.union(Self::D).bits();
        }
    }

    neobit! {
        pub struct SingleFlag: u32 {
            const ONLY = 0x8000_0000;
        }
    }

    neobit! {
        pub struct Flags64: u64 {
            const A = 0x01;
            const B = 0x04;
            const C = 0x10;
            const D = 0x40;
            const E = 0x100;
        }
    }

    neobit! {
        pub struct Flags128: u128 {
            const A = 0x0000_0000_0000_0001;
            const B = 0x0000_0000_0000_0002;
            const C = 0x0000_0000_0000_0004;
            const D = 0x8000_0000_0000_0000;
        }
    }

    neobit! {
        pub struct SignedFlags8: i8 {
            const A = 0b0001;
            const B = 0b0010;
            const C = 0b0100;
        }
    }

    neobit! {
        pub struct SignedFlags32: i32 {
            const POSITIVE = 0x01;
            const OPTION_B = 0x02;
            const NEGATIVE_BIT = 0x8000_0000u32 as i32;
        }
    }

    neobit! {
        pub struct SignedFlags128: i128 {
            const A = 0x0000_0000_0000_0001;
            const B = 0x0000_0000_0000_0002;
            const NEG = -1i128;
        }
    }

    macro_rules! test_int_width_roundtrip {
        ($test_name:ident, $ty:ty, $raw:ty, $sample:expr) => {
            #[test]
            fn $test_name() {
                let val: $raw = $sample;
                let flags: $ty = val.into();
                assert_eq!(flags.bits(), val);

                let back: $raw = flags.into();
                assert_eq!(back, val);

                assert!(<$ty>::all().is_all_known());
            }
        };
    }

    test_int_width_roundtrip!(test_flags8_roundtrip, Flags8, u8, 0xFF);
    test_int_width_roundtrip!(test_flags16_roundtrip, Flags16, u16, 0xFFFF);
    test_int_width_roundtrip!(test_flags32_roundtrip, Flags32, u32, 0xFFFF_FFFF);
    test_int_width_roundtrip!(test_flags64_roundtrip, Flags64, u64, 0xFFFF_FFFF_FFFF_FFFF);
    test_int_width_roundtrip!(test_flags128_roundtrip, Flags128, u128, u128::MAX);
    test_int_width_roundtrip!(test_signed_flags8_roundtrip, SignedFlags8, i8, 0x7F);
    test_int_width_roundtrip!(
        test_signed_flags32_roundtrip,
        SignedFlags32,
        i32,
        0x7FFF_FFFF
    );
    test_int_width_roundtrip!(
        test_signed_flags128_roundtrip,
        SignedFlags128,
        i128,
        0x7FFF_FFFF_FFFF_FFFF
    );

    #[test]
    fn test_flags8_basic_and_operations() {
        let all = Flags8::all();
        assert!(all.contains(Flags8::A));
        assert!(all.contains(Flags8::B));
        assert!(all.contains(Flags8::C));
        assert!(all.contains(Flags8::D));
        assert_eq!(all.bits(), 0b1111);

        let without_b = all.difference(Flags8::B);
        assert!(without_b.contains(Flags8::A));
        assert!(without_b.contains(Flags8::C));
        assert!(!without_b.contains(Flags8::B));

        let a = Flags8::A;
        assert_eq!(all.intersection(a), a);
        assert_eq!(all.union(a), all);

        let complement = all.complement();
        assert!(!complement.contains(Flags8::A));
        assert!(!complement.contains(Flags8::B));
        assert!(!complement.contains(Flags8::C));
        assert!(!complement.contains(Flags8::D));
        assert_eq!(complement.complement(), all);
    }

    #[test]
    fn test_flags8_debug_and_formatting() {
        assert_eq!(format!("{:?}", Flags8::A), "Flags8(A)");
        assert_eq!(format!("{:?}", Flags8::A | Flags8::B), "Flags8(A | B)");
        assert_eq!(format!("{:?}", Flags8::all()), "Flags8(A | B | C | D)");
        assert_eq!(format!("{:?}", Flags8::empty()), "Flags8(empty)");
        assert_eq!(
            format!("{:?}", Flags8::from(0b1000_0001)),
            "Flags8(A | 0x80)"
        );
        assert_eq!(format!("{:?}", Flags8::from(0b1000_0000)), "Flags8(0x80)");

        let ab = Flags8::A | Flags8::B;
        assert_eq!(format!("{:b}", ab), "11");
        assert_eq!(format!("{:08b}", ab), "00000011");
        assert_eq!(format!("{:#010b}", ab), "0b00000011");

        let ad = Flags8::A | Flags8::D;
        assert_eq!(format!("{:x}", ad), "9");
        assert_eq!(format!("{:X}", ad), "9");
        assert_eq!(format!("{:o}", ad), "11");

        let f_all = Flags8::all();
        assert_eq!(format!("{:x}", f_all), "f");
        assert_eq!(format!("{:X}", f_all), "F");
        assert_eq!(format!("{:o}", f_all), "17");
    }

    #[test]
    fn test_flags8_unknown_bits_and_truncate() {
        let all = Flags8::all();
        let with_unknown = all.union(Flags8::from(0b1000_0000));

        assert!(with_unknown.contains(Flags8::A));
        assert!(with_unknown.contains(Flags8::B));
        assert!(with_unknown.contains(Flags8::C));
        assert!(with_unknown.contains(Flags8::D));
        assert_eq!(with_unknown.bits(), 0b1000_1111);
        assert!(!with_unknown.is_all());
        assert!(with_unknown.is_all_known());
        assert!(!Flags8::A.is_all_known());

        let truncated = Flags8::from_bits_truncate(0b10111);
        assert_eq!(truncated.bits(), 0b111);
        assert!(truncated.contains(Flags8::A));
        assert!(truncated.contains(Flags8::B));
        assert!(truncated.contains(Flags8::C));
        assert!(!truncated.contains(Flags8::D));
    }

    #[test]
    fn test_flags16_and_empty_flags() {
        let flags = Flags16::A | Flags16::B;
        assert_eq!(flags.bits(), 0x0101);
        assert_eq!(format!("{:?}", flags), "Flags16(A | B)");
        assert!(Flags16::from(0xFFFF).is_all_known());

        let empty_all = EmptyFlags::all();
        assert!(empty_all.is_empty());
        assert_eq!(empty_all.bits(), 0);
    }

    #[test]
    fn test_flags32_const_ops() {
        const CONST_UNION: Flags32 = Flags32::A.union(Flags32::B);
        const CONST_INTERSECTION: Flags32 = Flags32::AB.intersection(Flags32::A);
        const CONST_DIFFERENCE: Flags32 = Flags32::all().difference(Flags32::AB);
        const CONST_SYMMETRIC_DIFF: Flags32 = Flags32::AB.symmetric_difference(Flags32::CD);
        const CONST_COMPLEMENT: Flags32 = Flags32::A.complement();
        const CONST_EMPTY: Flags32 = Flags32::empty();
        const CONST_FROM_BITS: Flags32 = Flags32::from_bits_retain(0xFF);
        const IS_EMPTY: bool = Flags32::empty().is_empty();
        const CONTAINS: bool = Flags32::AB.contains(Flags32::A);
        const INTERSECTS: bool = Flags32::AB.intersects(Flags32::A);
        const BITS: u32 = Flags32::AB.bits();
        const COMPLEX: Flags32 = Flags32::A
            .union(Flags32::B)
            .union(Flags32::C)
            .difference(Flags32::B);
        const ALL_FLAGS: Flags32 = Flags32::all();
        const ALL_BITS: u32 = Flags32::all().bits();

        assert_eq!(CONST_UNION, Flags32::AB);
        assert_eq!(CONST_UNION.bits(), 0b0011);
        assert_eq!(CONST_INTERSECTION, Flags32::A);
        assert_eq!(CONST_DIFFERENCE, Flags32::CD);
        assert_eq!(CONST_SYMMETRIC_DIFF, Flags32::all());
        assert_eq!(CONST_COMPLEMENT.bits(), !1u32);
        assert!(CONST_EMPTY.is_empty());
        assert_eq!(CONST_FROM_BITS.bits(), 0xFF);
        assert!(IS_EMPTY);
        assert!(CONTAINS);
        assert!(INTERSECTS);
        assert_eq!(BITS, 0b0011);

        assert_eq!(COMPLEX.bits(), 0b0101);
        assert!(COMPLEX.contains(Flags32::A));
        assert!(!COMPLEX.contains(Flags32::B));
        assert!(COMPLEX.contains(Flags32::C));

        assert_eq!(ALL_FLAGS.bits(), 0b1111);
        assert_eq!(ALL_BITS, 0b1111);
        assert!(ALL_FLAGS.contains(Flags32::A));
        assert!(ALL_FLAGS.contains(Flags32::B));
        assert!(ALL_FLAGS.contains(Flags32::C));
        assert!(ALL_FLAGS.contains(Flags32::D));
        assert!(ALL_FLAGS.contains(Flags32::AB.union(Flags32::CD)));
    }

    #[test]
    fn test_flags32_debug_and_single_flag() {
        assert_eq!(format!("{:?}", Flags32::A | Flags32::D), "Flags32(A | D)");
        assert!(Flags32::from(0xFFFF_FFFF).is_all_known());

        let single = SingleFlag::all();
        assert!(single.contains(SingleFlag::ONLY));
        assert_eq!(single.bits(), 0x8000_0000);
    }

    #[test]
    fn test_flags64_basic() {
        let all = Flags64::all();
        assert!(all.contains(Flags64::A));
        assert!(all.contains(Flags64::B));
        assert!(all.contains(Flags64::C));
        assert!(all.contains(Flags64::D));
        assert!(all.contains(Flags64::E));
        assert_eq!(all.bits(), 0x01 | 0x04 | 0x10 | 0x40 | 0x100);
    }

    #[test]
    fn test_flags128_basic_high_bit_and_all() {
        let flags = Flags128::A | Flags128::B;
        assert!(flags.contains(Flags128::A));
        assert!(flags.contains(Flags128::B));
        assert!(!flags.contains(Flags128::C));
        assert!(!flags.contains(Flags128::D));

        assert_eq!(Flags128::D.bits(), 0x8000_0000_0000_0000);
        assert_eq!((Flags128::A | Flags128::D).bits(), 0x8000_0000_0000_0001);

        let all = Flags128::all();
        assert!(all.contains(Flags128::A));
        assert!(all.contains(Flags128::B));
        assert!(all.contains(Flags128::C));
        assert!(all.contains(Flags128::D));
    }

    #[test]
    fn test_flags128_debug_and_complement() {
        let flags = Flags128::A | Flags128::D;
        assert_eq!(format!("{:?}", flags), "Flags128(A | D)");
        assert_eq!((!Flags128::A).bits(), !1u128);
    }

    #[test]
    fn test_signed_flags8_operations() {
        let flags = SignedFlags8::A | SignedFlags8::B;
        assert!(flags.contains(SignedFlags8::A));
        assert!(flags.contains(SignedFlags8::B));
        assert!(!flags.contains(SignedFlags8::C));

        assert_eq!((!SignedFlags8::A).bits(), -2);
        assert_eq!(SignedFlags8::A.complement().bits(), -2);

        let all = SignedFlags8::A | SignedFlags8::B | SignedFlags8::C;
        let without_a = all.difference(SignedFlags8::A);
        assert!(!without_a.contains(SignedFlags8::A));
        assert!(without_a.contains(SignedFlags8::B));
        assert!(without_a.contains(SignedFlags8::C));
    }

    #[test]
    fn test_signed_flags8_negative_and_debug() {
        let neg: SignedFlags8 = (-1i8).into();
        assert_eq!(neg.bits(), -1);

        assert_eq!(
            format!("{:?}", SignedFlags8::A | SignedFlags8::B),
            "SignedFlags8(A | B)"
        );
        assert_eq!(
            format!("{:?}", SignedFlags8::from(0x71)),
            "SignedFlags8(A | 0x70)"
        );
    }

    #[test]
    fn test_signed_flags32_all_and_c_ffi() {
        let all = SignedFlags32::all();
        assert!(all.contains(SignedFlags32::POSITIVE));
        assert!(all.contains(SignedFlags32::OPTION_B));
        assert!(all.contains(SignedFlags32::NEGATIVE_BIT));
        assert_eq!(all.bits(), 0x8000_0003u32 as i32);

        fn simulate_c_call(flags: i32) -> i32 {
            flags
        }

        let c_flags = SignedFlags32::POSITIVE | SignedFlags32::OPTION_B;
        assert_eq!(simulate_c_call(c_flags.into()), 0x03);
    }

    #[test]
    fn test_signed_flags128_all() {
        let flags = SignedFlags128::A | SignedFlags128::B;
        assert!(flags.contains(SignedFlags128::A));
        assert!(flags.contains(SignedFlags128::B));

        assert_eq!(SignedFlags128::NEG.bits(), -1i128);
        assert_eq!(SignedFlags128::from(-1i128).bits(), -1i128);

        let neg_or_a = SignedFlags128::A | SignedFlags128::NEG;
        assert_eq!(
            format!("{:?}", neg_or_a),
            "SignedFlags128(A | B | 0xfffffffffffffffffffffffffffffffc)"
        );

        assert_eq!((!SignedFlags128::A).bits(), -2i128);
    }
}
