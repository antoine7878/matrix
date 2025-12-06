use crate::num::Num;
use crate::vector::Vector;

#[allow(dead_code)]
pub fn angle_cos<K: Num, const N: usize>(u: &Vector<K, N>, v: &Vector<K, N>) -> K {
    let n_u = u.norm();
    let n_v = v.norm();
    assert_ne!(n_u, K::zero());
    assert_ne!(n_v, K::zero());
    u.dot(v) / (n_u * n_v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;
    use assert_float_eq::assert_f64_near;

    #[test]
    fn cos1() {
        let u = Vector::from([1., 0.]);
        let v = Vector::from([1., 0.]);
        assert_f64_near!(angle_cos(&u, &v), 1.0);
    }

    #[test]
    fn cos2() {
        let u = Vector::from([1., 0.]);
        let v = Vector::from([0., 1.]);
        assert_f64_near!(angle_cos(&u, &v), 0.0);
    }

    #[test]
    fn cos3() {
        let u = Vector::from([-1., 1.]);
        let v = Vector::from([1., -1.]);
        assert_f64_near!(angle_cos(&u, &v), -1.0);
    }

    #[test]
    fn cos4() {
        let u = Vector::from([2., 1.]);
        let v = Vector::from([4., 2.]);
        assert_f64_near!(angle_cos(&u, &v), 1.0);
    }

    #[test]
    fn cos5() {
        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([4., 5., 6.]);
        assert_f64_near!(angle_cos(&u, &v), 0.9746318461970762);
    }

    #[test]
    fn cos6() {
        let u = Vector::from([Complex::from(1.), Complex::from(2.), Complex::from(3.)]);
        let v = Vector::from([Complex::from(4.), Complex::from(5.), Complex::from(6.)]);
        assert_f64_near!(angle_cos(&u, &v).re(), 0.9746318461970762);
        assert_f64_near!(angle_cos(&u, &v).im(), 0.);
    }

    #[test]
    fn cos7() {
        let u = Vector::from([Complex::from((4., 1.)), Complex::from((2., 2.)), Complex::from((3., 3.))]);
        let v = Vector::from([Complex::from((4., 4.)), Complex::from((5., 5.)), Complex::from((6., 6.))]);
        assert_f64_near!(angle_cos(&u, &v).re(), 1.0157429759245917);
        assert_f64_near!(angle_cos(&u, &v).im(), 0.051994674960119565);
    }
}
