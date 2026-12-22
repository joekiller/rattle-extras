//! `repr_enum!`: an enum with names and optional numbers, and the conversions between them.
//!
//! Covers what the `strum` and `num_enum` derives are most often used for. It is a plain
//! `macro_rules!`, so it needs no procedural macros and no build script.
//!
//! # What it writes
//! - The enum itself, with your attributes and derives. It has to be `Copy`.
//! - `Display`, which writes a variant's name, and `FromStr`, which reads any of its names.
//! - [`Enumerated`]: `COUNT`, `VARIANTS`, `name` and `iter`.
//! - If the variants have numbers: `TryFrom<u32>`, `From<Enum> for u32` and [`Numbered`].
//!
//! # Examples
//! ```
//! use repr_enum::{repr_enum, Enumerated, Numbered};
//!
//! repr_enum! {
//!     /// The quality of an item.
//!     #[derive(Debug, Clone, Copy, PartialEq, Eq)]
//!     pub enum Quality: u32 {
//!         Normal = 0 => "Normal",
//!         // The first name is the one that is written. The others are only read.
//!         Collectors = 14 => "Collector's" | "Collectors",
//!     }
//! }
//!
//! assert_eq!(Quality::try_from(14), Ok(Quality::Collectors));
//! assert_eq!(Quality::try_from(3).unwrap_err().number, 3);
//! assert_eq!("Collectors".parse(), Ok(Quality::Collectors));
//! assert_eq!(Quality::Collectors.to_string(), "Collector's");
//! assert_eq!(u32::from(Quality::Collectors), 14);
//! assert_eq!(Quality::iter().count(), Quality::COUNT);
//! ```

use std::fmt;
use std::marker::PhantomData;

/// An enum whose variants can be listed and have names.
pub trait Enumerated: Sized + Copy + 'static {
    /// The number of variants.
    const COUNT: usize;
    /// Every variant, in the order that they are declared.
    const VARIANTS: &'static [Self];

    /// The name that `Display` writes.
    fn name(&self) -> &'static str;

    /// Goes through every variant, in the order that they are declared.
    fn iter() -> std::iter::Copied<std::slice::Iter<'static, Self>> {
        Self::VARIANTS.iter().copied()
    }
}

/// An enum whose variants have numbers.
pub trait Numbered: Sized {
    /// The type of the numbers.
    type Primitive;

    /// Finds the variant with this number.
    fn try_from_primitive(number: Self::Primitive) -> Result<Self, UnknownNumber<Self>>;
}

/// No variant of `E` has this number.
pub struct UnknownNumber<E> {
    /// The number that was looked up.
    pub number: u32,
    // `fn() -> E` makes this `Send`, `Sync` and `Copy` whatever `E` is, since it holds no `E`.
    of: PhantomData<fn() -> E>,
}

impl<E> UnknownNumber<E> {
    /// An error for this number.
    pub fn new(number: u32) -> Self {
        Self { number, of: PhantomData }
    }
}

// These are written out, since a derive would ask the same of `E`.
impl<E> Clone for UnknownNumber<E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E> Copy for UnknownNumber<E> {}

impl<E> PartialEq for UnknownNumber<E> {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number
    }
}

impl<E> Eq for UnknownNumber<E> {}

impl<E> fmt::Debug for UnknownNumber<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnknownNumber").field("number", &self.number).finish()
    }
}

impl<E> fmt::Display for UnknownNumber<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "No variant has the number {}", self.number)
    }
}

impl<E> std::error::Error for UnknownNumber<E> {}

/// No variant has this name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownName;

impl fmt::Display for UnknownName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("No variant has this name")
    }
}

impl std::error::Error for UnknownName {}

/// Declares an enum with names and optional numbers. See the crate's page.
#[macro_export]
macro_rules! repr_enum {
    // With numbers. The first arm, since only here does a `:` follow the enum's name.
    (
        $(#[$attribute:meta])*
        $visibility:vis enum $Enum:ident: u32 {
            $(
                $(#[$variant_attribute:meta])*
                $Variant:ident = $number:expr => $name:literal $(| $other:literal)*
            ),+ $(,)?
        }
    ) => {
        $(#[$attribute])*
        #[repr(u32)]
        $visibility enum $Enum {
            $($(#[$variant_attribute])* $Variant = $number),+
        }

        $crate::repr_enum!(@names $Enum { $($Variant => $name $(| $other)*),+ });

        impl TryFrom<u32> for $Enum {
            type Error = $crate::UnknownNumber<Self>;

            // The numbers may be any constant expression, which a pattern can't be. So this
            // compares with each in turn, which the compiler turns into a jump table.
            fn try_from(number: u32) -> Result<Self, Self::Error> {
                $(if number == $Enum::$Variant as u32 {
                    return Ok($Enum::$Variant);
                })+
                Err($crate::UnknownNumber::new(number))
            }
        }

        impl $crate::Numbered for $Enum {
            type Primitive = u32;

            fn try_from_primitive(number: u32) -> Result<Self, $crate::UnknownNumber<Self>> {
                Self::try_from(number)
            }
        }

        impl From<$Enum> for u32 {
            fn from(value: $Enum) -> u32 {
                value as u32
            }
        }
    };
    // Without numbers.
    (
        $(#[$attribute:meta])*
        $visibility:vis enum $Enum:ident {
            $(
                $(#[$variant_attribute:meta])*
                $Variant:ident => $name:literal $(| $other:literal)*
            ),+ $(,)?
        }
    ) => {
        $(#[$attribute])*
        $visibility enum $Enum {
            $($(#[$variant_attribute])* $Variant),+
        }

        $crate::repr_enum!(@names $Enum { $($Variant => $name $(| $other)*),+ });
    };
    (@one $Variant:ident) => { 1 };
    // What both kinds share.
    (@names $Enum:ident { $($Variant:ident => $name:literal $(| $other:literal)*),+ }) => {
        impl $crate::Enumerated for $Enum {
            // `[..].len()` would make every crate that uses this need `const_eval` in Rattle.
            const COUNT: usize = 0 $(+ $crate::repr_enum!(@one $Variant))+;
            const VARIANTS: &'static [Self] = &[$($Enum::$Variant),+];

            fn name(&self) -> &'static str {
                match self {
                    $($Enum::$Variant => $name),+
                }
            }
        }

        impl std::fmt::Display for $Enum {
            // `pad` applies a width such as `{:>10}`.
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.pad($crate::Enumerated::name(self))
            }
        }

        impl std::str::FromStr for $Enum {
            type Err = $crate::UnknownName;

            // Two variants may share a name, as some of Valve's do. Then the first one is read.
            #[allow(unreachable_patterns)]
            fn from_str(name: &str) -> Result<Self, Self::Err> {
                match name {
                    $($name $(| $other)* => Ok($Enum::$Variant),)+
                    _ => Err($crate::UnknownName),
                }
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::{Enumerated, Numbered, UnknownName, UnknownNumber};

    repr_enum! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        enum Flag: u32 {
            Trade = 1 << 0 => "trade",
            /// Written as "craft".
            Craft = 1 << 1 => "craft" | "crafting" | "Craft",
        }
    }

    repr_enum! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        enum Slot {
            #[default]
            Primary => "primary",
            Melee => "melee",
        }
    }

    #[test]
    fn numbers_go_both_ways() {
        for flag in Flag::iter() {
            assert_eq!(Flag::try_from(u32::from(flag)), Ok(flag));
        }
        assert_eq!(Flag::try_from_primitive(3), Err(UnknownNumber::new(3)));
    }

    #[test]
    fn names_go_both_ways() {
        for flag in Flag::iter() {
            assert_eq!(flag.to_string().parse(), Ok(flag));
        }
        assert_eq!("Craft".parse(), Ok(Flag::Craft));
        assert_eq!("CRAFT".parse::<Flag>(), Err(UnknownName));
        assert_eq!(format!("{:>6}", Flag::Trade), " trade");
    }

    #[test]
    fn works_without_numbers() {
        assert_eq!(Slot::COUNT, 2);
        assert_eq!(Slot::VARIANTS, [Slot::Primary, Slot::Melee]);
        assert_eq!(Slot::default().name(), "primary");
        assert_eq!("melee".parse(), Ok(Slot::Melee));
    }
}
