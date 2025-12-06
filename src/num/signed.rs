use crate::num::{Complex, Ids};
use std::ops::Neg;

#[allow(dead_code)]
pub trait Signed: Sized + PartialEq + PartialOrd + Ids + Neg<Output = Self> {
    fn abs(self) -> Self {
        if self < Self::zero() {
            -self
        } else {
            self
        }
    }
}

impl Signed for f32 {}
impl Signed for f64 {}
impl Signed for i32 {}
impl Signed for i64 {}
impl Signed for Complex {
    fn abs(self) -> Self {
        Complex::from((self.re() * self.re() + self.im() * self.im()).sqrt())
    }
}
