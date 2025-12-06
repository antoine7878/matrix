use crate::num::{Complex, Signed};

#[allow(dead_code)]
pub trait Sqrt {
    fn sqrt(self) -> Self;
}

impl Sqrt for f32 {
    fn sqrt(self) -> Self {
        self.sqrt()
    }
}
impl Sqrt for f64 {
    fn sqrt(self) -> Self {
        self.sqrt()
    }
}
impl Sqrt for i32 {
    fn sqrt(self) -> Self {
        self.isqrt()
    }
}

impl Sqrt for i64 {
    fn sqrt(self) -> Self {
        self.isqrt()
    }
}

impl Sqrt for Complex {
    fn sqrt(self) -> Self {
        let sign = if self.im() > 0. { 1. } else { -1. };
        let abs = self.abs().re();
        let re = ((abs + self.re()) / 2.).sqrt();
        let im = sign * ((abs - self.re()) / 2.).sqrt();
        Complex::from((re, im))
    }
}
