use core::fmt::{Debug, Display};
use std::iter::{Sum, Product};
use std::ops::{Add, Div, Mul, Sub};

mod sqrt;
pub use sqrt::Sqrt;

mod ids;
pub use ids::Ids;

mod signed;
pub use signed::Signed;

mod complex;
pub use complex::Complex;

#[allow(dead_code)]
pub trait Num:
    Add<Output = Self>
    + Sum
    + Product
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Signed
    + Ids
    + Clone
    + Copy
    + PartialEq
    + PartialOrd
    + Sqrt
    + Debug
    + Display
{
}

impl Num for f32 {}
impl Num for f64 {}
impl Num for i32 {}
impl Num for i64 {}
impl Num for Complex {}
