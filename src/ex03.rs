use crate::num::Num;

use crate::vector::Vector;

impl<K: Num, const N: usize> Vector<K, N> {
    pub fn dot(&self, v: &Vector<K, N>) -> K {
        self.iter().zip(v.iter()).fold(K::zero(), |acc, (&u, &v)| acc + u * v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;
    use assert_float_eq::assert_f64_near;

    #[test]
    fn dot1() {
        let u = Vector::from([0., 0.]);
        let v = Vector::from([1., 1.]);
        assert_f64_near!(u.dot(&v), 0.);
    }

    #[test]
    fn dot2() {
        let u = Vector::from([1., 1.]);
        let v = Vector::from([1., 1.]);
        assert_f64_near!(u.dot(&v), 2.);
    }

    #[test]
    fn dot3() {
        let u = Vector::from([-1., 6.]);
        let v = Vector::from([3., 2.]);
        assert_f64_near!(u.dot(&v), 9.);
    }
    #[test]

    fn dot4() {
        let u = Vector::from([Complex::from((-1., 1.)), Complex::from((-3., 0.))]);
        let v = Vector::from([Complex::from((-3., 1.)), Complex::from((-1., 3.))]);
        assert_eq!(u.dot(&v), Complex::from((5., -13.)));
    }
}
