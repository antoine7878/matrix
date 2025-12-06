use crate::num::Num;
use crate::vector::Vector;

impl<K: Num, const N: usize> Vector<K, N> {
    pub fn norm_1(&self) -> K {
        self.iter().fold(K::zero(), |acc, &v| acc + v.abs())
    }

    pub fn norm(&self) -> K {
        self.iter().fold(K::zero(), |acc, &v| acc + v * v).sqrt()
    }

    pub fn norm_inf(&self) -> K {
        self.iter().fold(K::zero(), |acc, &v| if acc < v.abs() { v.abs() } else { acc })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;
    use assert_float_eq::assert_f64_near;

    #[test]
    fn norm1() {
        let u = Vector::from([0., 0., 0.]);
        assert_f64_near!(u.norm_1(), 0.);
        assert_f64_near!(u.norm(), 0.);
        assert_f64_near!(u.norm_inf(), 0.);
    }

    #[test]
    fn norm2() {
        let u = Vector::from([1., 2., 3.]);
        assert_f64_near!(u.norm_1(), 6.);
        assert_f64_near!(u.norm(), 3.7416573867739413);
        assert_f64_near!(u.norm_inf(), 3.);
    }

    #[test]
    fn norm3() {
        let u = Vector::from([-1., -2.]);
        assert_f64_near!(u.norm_1(), 3.);
        assert_f64_near!(u.norm(), 2.23606797749979);
        assert_f64_near!(u.norm_inf(), 2.);
    }

    #[test]
    fn norm4() {
        let u = Vector::from([Complex::from((1., 1.)), Complex::from((3., 1.))]);
        assert_eq!(u.norm_1(), Complex::from(4.576491222541475));
        assert_eq!(u.norm(), Complex::from((3.1075479480600747, 1.2871885058111654)));
        assert_eq!(u.norm_inf(), Complex::from(3.1622776601683795));
    }
}
