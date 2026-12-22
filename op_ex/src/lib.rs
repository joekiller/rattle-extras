//! `impl_op_ex!`: write one arithmetic operator once, get every owned and borrowed form of it.
//!
//! Stands in for the `auto_ops` crate's macro of the same name, which its callers can keep using
//! unchanged. It is a plain `macro_rules!`, so it needs no procedural macros and no build script.
//!
//! # Flow
//! 1. The first token picks the operator, and with it the trait and the method (`+` is `Add::add`).
//! 2. Each operand that is written `&T` may be passed as `T` or as `&T`. One written `T` is only
//!    ever passed by value, which suits small numbers.
//! 3. The body is expanded once, in the impl whose operands are as written. Every other form only
//!    borrows its operands and calls that one, so the logic exists in one place.
//!
//! # Examples
//! ```
//! use op_ex::impl_op_ex;
//!
//! #[derive(Debug, Clone, Copy, PartialEq)]
//! struct Metres(i64);
//!
//! impl_op_ex!(+ |a: &Metres, b: &Metres| -> Metres { Metres(a.0 + b.0) });
//! impl_op_ex!(*= |a: &mut Metres, times: i64| { a.0 *= times; });
//!
//! let mut length = Metres(2) + &Metres(3);
//! length *= 2;
//! assert_eq!(length, Metres(10));
//! ```

/// Implements an operator for the owned and borrowed forms of its operands. See the crate's page.
#[macro_export]
macro_rules! impl_op_ex {
    // The assigning operators come first: `+=` is one token, so it never reaches the `+` rules.
    (+= $($rest:tt)*) => { $crate::impl_assign_op!(AddAssign, add_assign, $($rest)*); };
    (-= $($rest:tt)*) => { $crate::impl_assign_op!(SubAssign, sub_assign, $($rest)*); };
    (*= $($rest:tt)*) => { $crate::impl_assign_op!(MulAssign, mul_assign, $($rest)*); };
    (/= $($rest:tt)*) => { $crate::impl_assign_op!(DivAssign, div_assign, $($rest)*); };
    (%= $($rest:tt)*) => { $crate::impl_assign_op!(RemAssign, rem_assign, $($rest)*); };
    (+ $($rest:tt)*) => { $crate::impl_binary_op!(Add, add, $($rest)*); };
    (- $($rest:tt)*) => { $crate::impl_binary_op!(Sub, sub, $($rest)*); };
    (* $($rest:tt)*) => { $crate::impl_binary_op!(Mul, mul, $($rest)*); };
    (/ $($rest:tt)*) => { $crate::impl_binary_op!(Div, div, $($rest)*); };
    (% $($rest:tt)*) => { $crate::impl_binary_op!(Rem, rem, $($rest)*); };
}

/// The operators that return a value. Called by [`impl_op_ex!`].
#[doc(hidden)]
#[macro_export]
macro_rules! impl_binary_op {
    // Both operands borrowed: four impls, of which `&A op &B` holds the body.
    ($Trait:ident, $method:ident, |$a:ident: &$A:ty, $b:ident: &$B:ty| -> $Out:ty $body:block) => {
        impl std::ops::$Trait<&$B> for &$A {
            type Output = $Out;
            fn $method(self, other: &$B) -> $Out {
                let $a: &$A = self;
                let $b: &$B = other;
                $body
            }
        }
        impl std::ops::$Trait<$B> for &$A {
            type Output = $Out;
            fn $method(self, other: $B) -> $Out { std::ops::$Trait::$method(self, &other) }
        }
        impl std::ops::$Trait<&$B> for $A {
            type Output = $Out;
            fn $method(self, other: &$B) -> $Out { std::ops::$Trait::$method(&self, other) }
        }
        impl std::ops::$Trait<$B> for $A {
            type Output = $Out;
            fn $method(self, other: $B) -> $Out { std::ops::$Trait::$method(&self, &other) }
        }
    };
    // The right operand by value: two impls, of which `&A op B` holds the body.
    ($Trait:ident, $method:ident, |$a:ident: &$A:ty, $b:ident: $B:ty| -> $Out:ty $body:block) => {
        impl std::ops::$Trait<$B> for &$A {
            type Output = $Out;
            fn $method(self, other: $B) -> $Out {
                let $a: &$A = self;
                let $b: $B = other;
                $body
            }
        }
        impl std::ops::$Trait<$B> for $A {
            type Output = $Out;
            fn $method(self, other: $B) -> $Out { std::ops::$Trait::$method(&self, other) }
        }
    };
}

/// The operators that change their left operand. Called by [`impl_op_ex!`].
#[doc(hidden)]
#[macro_export]
macro_rules! impl_assign_op {
    // The right operand borrowed: `op= &B` holds the body and `op= B` calls it.
    ($Trait:ident, $method:ident, |$a:ident: &mut $A:ty, $b:ident: &$B:ty| $body:block) => {
        impl std::ops::$Trait<&$B> for $A {
            fn $method(&mut self, other: &$B) {
                let $a: &mut $A = self;
                let $b: &$B = other;
                $body
            }
        }
        impl std::ops::$Trait<$B> for $A {
            fn $method(&mut self, other: $B) { std::ops::$Trait::$method(self, &other) }
        }
    };
    // The right operand by value: one impl.
    ($Trait:ident, $method:ident, |$a:ident: &mut $A:ty, $b:ident: $B:ty| $body:block) => {
        impl std::ops::$Trait<$B> for $A {
            fn $method(&mut self, other: $B) {
                let $a: &mut $A = self;
                let $b: $B = other;
                $body
            }
        }
    };
}

#[cfg(test)]
mod tests {
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Pair(i32, i32);

    crate::impl_op_ex!(+ |a: &Pair, b: &Pair| -> Pair { Pair(a.0 + b.0, a.1 + b.1) });
    crate::impl_op_ex!(% |a: &Pair, by: i32| -> Pair { Pair(a.0 % by, a.1 % by) });
    crate::impl_op_ex!(-= |a: &mut Pair, b: &Pair| { a.0 -= b.0; a.1 -= b.1; });
    crate::impl_op_ex!(/= |a: &mut Pair, by: i32| { a.0 /= by; a.1 /= by; });

    #[test]
    fn every_form_of_a_borrowed_pair_agrees() {
        let (a, b) = (Pair(1, 2), Pair(3, 4));

        assert_eq!(&a + &b, Pair(4, 6));
        assert_eq!(&a + b, Pair(4, 6));
        assert_eq!(a + &b, Pair(4, 6));
        assert_eq!(a + b, Pair(4, 6));
    }

    #[test]
    fn takes_a_number_by_value() {
        assert_eq!(Pair(7, 9) % 4, Pair(3, 1));
        assert_eq!(&Pair(7, 9) % 4, Pair(3, 1));
    }

    #[test]
    fn assigns() {
        let mut a = Pair(10, 20);

        a -= &Pair(1, 2);
        a -= Pair(1, 2);
        a /= 2;
        assert_eq!(a, Pair(4, 8));
    }
}
