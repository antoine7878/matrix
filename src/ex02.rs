use crate::num::Num;

use crate::matrix::Matrix;
use crate::vector::Vector;

impl<K: Num, const N: usize> Vector<K, N> {
    pub fn lerp(u: Vector<K, N>, v: Vector<K, N>, t: K) -> Vector<K, N> {
        if t == K::zero() {
            u
        } else if t == K::one() {
            v
        } else {
            let mut v = v.clone();
            v.sub(&u).scl(t).add(&u);
            v
        }
    }
}

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    pub fn lerp(u: Matrix<K, R, C>, v: Matrix<K, R, C>, t: K) -> Matrix<K, R, C> {
        if t == K::zero() {
            u
        } else if t == K::one() {
            v
        } else {
            let mut v = v.clone();
            v.sub(&u).scl(t).add(&u);
            v
        }
    }
}

#[allow(dead_code)]
pub fn lerp<V: Num>(u: V, v: V, t: V) -> V {
    if t == V::zero() {
        u
    } else if t == V::one() {
        v
    } else {
        u + (v - u) * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;
    use assert_float_eq::assert_f64_near;

    #[test]
    fn lerp1() {
        assert_f64_near!(lerp(0., 1., 0.), 0.);
    }

    #[test]
    fn lerp2() {
        assert_f64_near!(lerp(0., 1., 1.), 1.);
    }

    #[test]
    fn lerp3() {
        assert_f64_near!(lerp(0., 1., 0.5), 0.5);
    }

    #[test]
    fn lerp4() {
        assert_f64_near!(lerp(21., 42., 0.3), 27.3);
    }

    #[test]
    fn lerp5() {
        assert_eq!(
            lerp(Complex::from(21.), Complex::from(42.), Complex::from(0.3)),
            Complex::from(27.3)
        );
    }

    #[test]
    fn lerp6() {
        assert_eq!(
            lerp(
                Complex::from((21., 1.)),
                Complex::from((-3., 12.)),
                Complex::from((1., 1.))
            ),
            Complex::from((-14., -12.))
        );
    }

    #[test]
    fn lerp_vec() {
        let res = Vector::lerp([2., 1.].into(), [4., 2.].into(), 0.3);
        assert_eq!(res, [2.6, 1.3].into());
    }

    #[test]
    fn lerp_mat() {
        let res = Matrix::lerp(
            Matrix::from([[2., 1.], [3., 4.]]),
            Matrix::from([[20., 10.], [30., 40.]]),
            0.5,
        );
        assert_eq!(res, [[11., 5.5], [16.5, 22.]].into());
    }
}
