use crate::num::Num;

use crate::vector::Vector;

#[allow(dead_code)]
pub fn linear_combination<K: Num, const N: usize>(u: &[Vector<K, N>], coefs: &[K]) -> Vector<K, N> {
    assert_eq!(u.len(), coefs.len());
    assert_ne!(u.len(), 0);
    u.iter().zip(coefs.iter()).fold(Vector::<K, N>::zeros(), |mut acc, (v1, &c1)| {
        let mut a = v1.clone();
        acc.add(a.scl(c1));
        acc
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn linear_combination1() {
        let e1 = Vector::from([1., 0., 0.]);
        let e2 = Vector::from([0., 1., 0.]);
        let e3 = Vector::from([0., 0., 1.]);

        let res = linear_combination(&[e1, e2, e3], &[10., -2., 0.5]);
        assert_eq!(res, Vector::from([10., -2., 0.5]));
    }

    #[test]
    fn linear_combination2() {
        let v1 = Vector::from([1., 2., 3.]);
        let v2 = Vector::from([0., 10., -100.]);
        let res = linear_combination(&[v1, v2], &[10., -2.]);
        assert_eq!(res, Vector::from([10., 0., 230.]));
    }

    #[test]
    fn linear_combination3() {
        let v1 = Vector::from([Complex::from((1., 2.)), Complex::from(2.), Complex::from(3.)]);
        let v2 = Vector::from([Complex::from((0., 2.)), Complex::from((2., 1.)), Complex::from(3.)]);
        let res = linear_combination(&[v1, v2], &[Complex::from((-10., 4.)), Complex::from(-2.)]);
        assert_eq!(res, Vector::from([Complex::from((-18., -20.)), Complex::from((-24., 6.)), Complex::from((-36., 12.))]));
    }
}
