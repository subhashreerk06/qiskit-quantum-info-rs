//! Modular phase wrappers.

use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

macro_rules! define_phase {
    ($name:ident, $modulus:expr, $doc:literal) => {
        #[doc = $doc]
        ///
        /// Invariants:
        /// - the stored value is always the least non-negative residue modulo
        ///   the wrapper's modulus
        ///
        /// Canonical form:
        /// - the canonical representation is the least non-negative residue in
        ///   the range `0..modulus`
        ///
        /// Complexity:
        /// - construction and arithmetic are `O(1)`
        ///
        /// Panic safety:
        /// - this type is panic-free
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(u8);

        impl $name {
            /// The modulus used by this phase wrapper.
            pub const MODULUS: u8 = $modulus;

            /// Construct a canonical modular phase from an arbitrary integer.
            #[must_use]
            pub fn new(value: i32) -> Self {
                let modulus = i32::from(Self::MODULUS);
                let canonical = value.rem_euclid(modulus) as u8;
                Self(canonical)
            }

            /// Return the canonical least non-negative residue.
            #[must_use]
            pub const fn value(self) -> u8 {
                self.0
            }
        }

        impl Add for $name {
            type Output = Self;

            fn add(self, rhs: Self) -> Self::Output {
                Self::new(i32::from(self.value()) + i32::from(rhs.value()))
            }
        }

        impl AddAssign for $name {
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl Sub for $name {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self::Output {
                Self::new(i32::from(self.value()) - i32::from(rhs.value()))
            }
        }

        impl SubAssign for $name {
            fn sub_assign(&mut self, rhs: Self) {
                *self = *self - rhs;
            }
        }

        impl Neg for $name {
            type Output = Self;

            fn neg(self) -> Self::Output {
                Self::new(-i32::from(self.value()))
            }
        }
    };
}

define_phase!(Phase2, 2, "A phase wrapper modulo 2.");
define_phase!(Phase4, 4, "A phase wrapper modulo 4.");
define_phase!(Phase8, 8, "A phase wrapper modulo 8.");

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{Phase2, Phase4, Phase8};

    proptest! {
        #[test]
        fn phase2_addition_is_modular(a in -32i32..32, b in -32i32..32) {
            let phase = Phase2::new(a) + Phase2::new(b);
            prop_assert_eq!(phase.value(), (a + b).rem_euclid(2) as u8);
        }

        #[test]
        fn phase4_negation_is_modular(a in -64i32..64) {
            let phase = -Phase4::new(a);
            prop_assert_eq!(phase.value(), (-a).rem_euclid(4) as u8);
        }

        #[test]
        fn phase8_subtraction_is_modular(a in -128i32..128, b in -128i32..128) {
            let phase = Phase8::new(a) - Phase8::new(b);
            prop_assert_eq!(phase.value(), (a - b).rem_euclid(8) as u8);
        }
    }
}
