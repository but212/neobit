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
            #[inline(always)]
            pub const fn empty() -> Self {
                Self::from_bits_retain(0)
            }

            /// Creates a flags value from raw bits if all bits are valid.
            ///
            /// Returns `None` if any bits are set that don't correspond to a defined flag.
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
            #[inline(always)]
            pub const fn from_bits_truncate(bits: $int_ty) -> Self {
                Self::from_bits_retain(bits & Self::all().bits())
            }


            /// Creates a flags value from raw bits, retaining all bits.
            ///
            /// This does not validate the bits - unknown bits are preserved.
            #[inline(always)]
            pub const fn from_bits_retain(bits: $int_ty) -> Self {
                Self { bits }
            }

            /// Returns the raw bit value.
            #[inline(always)]
            pub const fn bits(self) -> $int_ty {
                self.bits
            }

            /// Sets or removes the specified flags based on a boolean condition.
            ///
            /// If `condition` is `true`, the flags in `other` are inserted.
            /// If `condition` is `false`, the flags in `other` are removed.
            #[inline(always)]
            pub fn set(&mut self, other: Self, condition: bool) {
                let m = (condition as $int_ty).wrapping_neg();
                self.bits = (self.bits & !other.bits) | (other.bits & m);
            }

            /// Returns the union of two flags (OR).
            ///
            /// This is the `const fn` equivalent of the `|` operator.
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
            /// # Warning
            ///
            /// For signed integer types, this follows Rust's two's complement
            /// semantics which may produce unexpected results.
            #[inline(always)]
            pub const fn complement(self) -> Self {
                Self::from_bits_retain(!self.bits)
            }

            /// Returns the union of all defined flags.
            #[inline(always)]
            pub const fn all() -> Self {
                Self::from_bits_retain(0 $(| ($flag_value))*)
            }

            /// Returns `true` if no flags are set.
            #[inline(always)]
            pub const fn is_empty(self) -> bool {
                self.bits == 0
            }

            /// Returns `true` if all defined flags are set and there are no unknown bits.
            ///
            /// To ignore unknown bits, use [`is_all_known`](Self::is_all_known).
            #[inline(always)]
            pub const fn is_all(self) -> bool {
                self.bits == Self::all().bits
            }

            /// Returns `true` if all defined flags are set, ignoring any unknown bits.
            ///
            /// This is useful when working with raw bits that may contain unknown information.
            #[inline(always)]
            pub const fn is_all_known(self) -> bool {
                self.contains(Self::all())
            }

            /// Returns `true` if all flags in `other` are contained in `self`.
            #[inline(always)]
            pub const fn contains(self, other: Self) -> bool {
                self.intersection(other).bits == other.bits
            }

            /// Returns `true` if any flags in `other` are contained in `self`.
            #[inline(always)]
            pub const fn intersects(self, other: Self) -> bool {
                !self.intersection(other).is_empty()
            }

            /// Inserts the flags in `other` into `self`.
            #[inline(always)]
            pub fn insert(&mut self, other: Self) {
                *self |= other;
            }

            /// Removes the flags in `other` from `self`.
            #[inline(always)]
            pub fn remove(&mut self, other: Self) {
                *self -= other;
            }

            /// Toggles the flags in `other` in `self`.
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
    /// across basis, derived Boolean algebra operations, and trait/mutator wrappers.
    #[kani::proof]
    fn proof_boolean_algebra_basis() {
        let a: u8 = kani::any();
        let b: u8 = kani::any();
        let fa = TestFlags::from_bits_retain(a);
        let fb = TestFlags::from_bits_retain(b);

        assert_eq!(fa.union(fb).bits(), a | b);
        assert_eq!((fa | fb).bits(), a | b);
        assert_eq!(fa.intersection(fb).bits(), a & b);
        assert_eq!((fa & fb).bits(), a & b);
        assert_eq!(fa.complement().bits(), !a);
        assert_eq!((!fa).bits(), !a);
        assert_eq!(fa.difference(fb).bits(), a & !b);
        assert_eq!((fa - fb).bits(), a & !b);
        assert_eq!(fa.symmetric_difference(fb).bits(), a ^ b);
        assert_eq!((fa ^ fb).bits(), a ^ b);
        assert_eq!(fa.contains(fb), (a & b) == b);
        assert_eq!(fa.intersects(fb), (a & b) != 0);
        assert_eq!(fa.is_empty(), a == 0);
        assert_eq!(TestFlags::default(), TestFlags::empty());
        assert_eq!(fa.is_all(), a == TestFlags::all().bits());
        assert_eq!(
            fa.is_all_known(),
            (a & TestFlags::all().bits()) == TestFlags::all().bits()
        );

        let mut m = fa;
        m |= fb;
        assert_eq!(m.bits(), a | b);

        let mut m = fa;
        m.insert(fb);
        assert_eq!(m.bits(), a | b);

        let mut m = fa;
        m &= fb;
        assert_eq!(m.bits(), a & b);

        let mut m = fa;
        m -= fb;
        assert_eq!(m.bits(), a & !b);

        let mut m = fa;
        m.remove(fb);
        assert_eq!(m.bits(), a & !b);

        let mut m = fa;
        m ^= fb;
        assert_eq!(m.bits(), a ^ b);

        let mut m = fa;
        m.toggle(fb);
        assert_eq!(m.bits(), a ^ b);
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
            const NEGATIVE_BIT = i32::MIN;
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

    macro_rules! test_int_width_basics {
        ($test_name:ident, $ty:ty, $expected_all_bits:expr, [$($flag:ident),+]) => {
            #[test]
            fn $test_name() {
                let all = <$ty>::all();
                assert_eq!(all.bits(), $expected_all_bits);
                $(
                    assert!(all.contains(<$ty>::$flag));
                )+

                let comp = all.complement();
                assert_eq!(comp, !all);
                assert_eq!(comp.complement(), all);
                $(
                    assert!(!comp.contains(<$ty>::$flag));
                )+
            }
        };
    }

    test_int_width_basics!(test_flags8_basics, Flags8, 0b1111, [A, B, C, D]);
    test_int_width_basics!(test_flags16_basics, Flags16, 0x0101, [A, B]);
    test_int_width_basics!(test_flags32_basics, Flags32, 0b1111, [A, B, C, D]);
    test_int_width_basics!(
        test_flags64_basics,
        Flags64,
        0x01 | 0x04 | 0x10 | 0x40 | 0x100,
        [A, B, C, D, E]
    );
    test_int_width_basics!(
        test_flags128_basics,
        Flags128,
        0x8000_0000_0000_0007,
        [A, B, C, D]
    );
    test_int_width_basics!(test_signed_flags8_basics, SignedFlags8, 0b0111, [A, B, C]);
    test_int_width_basics!(
        test_signed_flags32_basics,
        SignedFlags32,
        i32::MIN | 0x03,
        [POSITIVE, OPTION_B, NEGATIVE_BIT]
    );
    test_int_width_basics!(
        test_signed_flags128_basics,
        SignedFlags128,
        -1i128,
        [A, B, NEG]
    );

    #[test]
    #[allow(clippy::clone_on_copy)]
    fn test_flags8_runtime_ops_and_traits() {
        use std::collections::HashSet;

        assert_eq!(Flags8::default(), Flags8::empty());
        assert!(Flags8::all().is_all());
        assert!(!Flags8::A.is_all());

        assert_eq!(Flags8::from_bits(0b1111), Some(Flags8::all()));
        assert_eq!(Flags8::from_bits(0b1_0000), None);
        assert_eq!(
            Flags8::from_bits_truncate(0b10111),
            Flags8::A | Flags8::B | Flags8::C
        );

        let with_unknown = Flags8::all() | Flags8::from(0b1000_0000);
        assert!(!with_unknown.is_all());
        assert!(with_unknown.is_all_known());

        let mut flags = Flags8::empty();
        flags.set(Flags8::A, true);
        flags.set(Flags8::B, true);
        flags.set(Flags8::A, false);
        assert_eq!(flags, Flags8::B);

        flags.insert(Flags8::C);
        assert_eq!(flags, Flags8::B | Flags8::C);
        flags.remove(Flags8::B);
        assert_eq!(flags, Flags8::C);
        flags.toggle(Flags8::A);
        assert_eq!(flags, Flags8::A | Flags8::C);

        let mut assign = Flags8::A;
        assign |= Flags8::B;
        assert_eq!(assign, Flags8::A | Flags8::B);
        assign &= Flags8::B;
        assert_eq!(assign, Flags8::B);
        assign ^= Flags8::A;
        assert_eq!(assign, Flags8::A | Flags8::B);
        assign -= Flags8::B;
        assert_eq!(assign, Flags8::A);

        let cloned = assign.clone();
        assert_eq!(cloned, assign);
        assert!(Flags8::empty() < Flags8::A);
        assert!(Flags8::A < (Flags8::A | Flags8::B));

        let mut set = HashSet::new();
        set.insert(Flags8::from(0xFF));
        set.insert(Flags8::from(0xFF));
        set.insert(Flags8::from(0xFE));
        assert_eq!(set.len(), 2);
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
    fn test_flags16_and_empty_flags() {
        let flags = Flags16::A | Flags16::B;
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
    fn test_flags64_debug() {
        assert_eq!(
            format!("{:?}", Flags64::all()),
            "Flags64(A | B | C | D | E)"
        );
    }

    #[test]
    fn test_flags128_high_bit_and_debug() {
        let flags = Flags128::A | Flags128::B;
        assert!(flags.contains(Flags128::A));
        assert!(flags.contains(Flags128::B));
        assert!(!flags.contains(Flags128::C));
        assert!(!flags.contains(Flags128::D));

        assert_eq!(Flags128::D.bits(), 0x8000_0000_0000_0000);
        assert_eq!((Flags128::A | Flags128::D).bits(), 0x8000_0000_0000_0001);
        assert_eq!(
            format!("{:?}", Flags128::A | Flags128::D),
            "Flags128(A | D)"
        );
        assert_eq!((!Flags128::A).bits(), !1u128);
    }

    #[test]
    fn test_signed_flags8_ops() {
        assert_eq!((!SignedFlags8::A).bits(), -2);
        assert_eq!(SignedFlags8::A.complement().bits(), -2);

        let all = SignedFlags8::A | SignedFlags8::B | SignedFlags8::C;
        let without_a = all.difference(SignedFlags8::A);
        assert_eq!(without_a, SignedFlags8::B | SignedFlags8::C);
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
    fn test_signed_flags32_c_ffi() {
        let c_flags = SignedFlags32::POSITIVE | SignedFlags32::OPTION_B;
        assert_eq!(i32::from(c_flags), 0x03);
    }

    #[test]
    fn test_signed_flags128_negative_and_debug() {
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
