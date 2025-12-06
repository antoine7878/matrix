use core::f64;

use crate::num::Complex;

#[allow(dead_code)]
pub trait Ids {
    fn zero() -> Self;
    fn one() -> Self;
    fn is_zero(&self) -> bool;
}

impl Ids for f64 {
    fn zero() -> Self {
        0.
    }

    fn one() -> Self {
        1.
    }

    fn is_zero(&self) -> bool {
        *self < 10. * f64::EPSILON && *self > -10. * f64::EPSILON
    }
}

impl Ids for Complex {
    fn zero() -> Complex {
        Complex::from(0.)
    }

    fn one() -> Complex {
        Complex::from(1.)
    }

    fn is_zero(&self) -> bool {
        self.re().is_zero() && self.im().is_zero()
    }
}

impl Ids for f32 {
    fn zero() -> Self {
        0.
    }

    fn one() -> Self {
        1.
    }

    fn is_zero(&self) -> bool {
        *self < 10. * f32::EPSILON && *self > -10. * f32::EPSILON
    }
}

impl Ids for i32 {
    fn zero() -> Self {
        0
    }

    fn one() -> Self {
        1
    }

    fn is_zero(&self) -> bool {
        *self == Self::zero()
    }
}

impl Ids for i64 {
    fn zero() -> Self {
        0
    }

    fn one() -> Self {
        1
    }

    fn is_zero(&self) -> bool {
        *self == Self::zero()
    }
}
