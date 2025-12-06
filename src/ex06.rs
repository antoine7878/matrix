use crate::num::Num;

use crate::vector::Vector;

#[allow(dead_code)]
fn cross_product<K: Num>(u: &Vector<K, 3>, v: &Vector<K, 3>) -> Vector<K, 3> {
    Vector::from([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn cos1() {
        let u = Vector::from([0., 0., 1.]);
        let v = Vector::from([1., 0., 0.]);
        assert_eq!(cross_product(&u, &v), Vector::from([0., 1., 0.]));
    }

    #[test]
    fn cos2() {
        let u = Vector::from([1., 2., 3.]);
        let v = Vector::from([4., 5., 6.]);
        assert_eq!(cross_product(&u, &v), Vector::from([-3., 6., -3.]));
    }

    #[test]
    fn cos3() {
        let u = Vector::from([4., 2., -3.]);
        let v = Vector::from([-2., -5., 16.]);
        assert_eq!(cross_product(&u, &v), Vector::from([17., -58., -16.]));
    }

    #[test]
    fn cos4() {
        let u = Vector::from([Complex::from((4., 1.)), Complex::from((6., -1.)), Complex::from((3., 0.))]);
        let v = Vector::from([Complex::from((1., 5.)), Complex::from((3., 2.)), Complex::from((5., 2.))]);
        assert_eq!(cross_product(&u, &v), Vector::from([Complex::from((23., 1.)), Complex::from((-15., 2.)), Complex::from((-1., -18.))]));
    }
}
