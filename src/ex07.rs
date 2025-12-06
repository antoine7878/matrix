use crate::num::Num;

use crate::matrix::Matrix;
use crate::vector::Vector;

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    pub fn mul_vec(&self, vec: &Vector<K, C>) -> Vector<K, C> {
        let mut res = Vector::<K, C>::zeros();
        res.iter_mut()
            .zip(self.row_iter())
            .for_each(|(v, r)| *v = r.dot(vec));
        res
    }

    pub fn mul_mat<const O: usize>(&self, mat: &Matrix<K, C, O>) -> Matrix<K, R, O> {
        let mut res = Matrix::<K, R, O>::zeros();
        res.row_iter_mut()
            .zip(self.row_iter())
            .for_each(|(dst, row)| {
                dst.iter_mut()
                    .zip(mat.transpose().row_iter())
                    .for_each(|(val, col)| *val = col.dot(row));
            });
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn mul_vec1() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        let v = Vector::from([4., 2.]);
        assert_eq!(u.mul_vec(&v), Vector::from([4., 2.]));
    }

    #[test]
    fn mul_vec2() {
        let u = Matrix::from([[2., 0.], [0., 2.]]);
        let v = Vector::from([4., 2.]);
        assert_eq!(u.mul_vec(&v), Vector::from([8., 4.]));
    }

    #[test]
    fn mul_vec3() {
        let u = Matrix::from([[2., -2.], [-2., 2.]]);
        let v = Vector::from([4., 2.]);
        assert_eq!(u.mul_vec(&v), Vector::from([4., -4.]));
    }

    #[test]
    fn mul_mat1() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        let v = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(u.mul_mat(&v), Matrix::from([[1., 0.], [0., 1.]]));
    }

    #[test]
    fn mul_mat2() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        let v = Matrix::from([[2., 1.], [4., 2.]]);
        assert_eq!(u.mul_mat(&v), Matrix::from([[2., 1.], [4., 2.]]));
    }

    #[test]
    fn mul_mat3() {
        let u = Matrix::from([[3., -5.], [6., 8.]]);
        let v = Matrix::from([[2., 1.], [4., 2.]]);
        assert_eq!(u.mul_mat(&v), Matrix::from([[-14., -7.], [44., 22.]]));
    }

    #[test]
    fn mul_mat4() {
        let u = Matrix::from([[1., 2., 0.], [4., 3., -1.]]);
        let v = Matrix::from([[5., 1.], [2., 3.], [3., 4.]]);
        assert_eq!(u.mul_mat(&v), Matrix::from([[9., 7.], [23., 9.]]));
    }

    #[test]
    fn mul_mat5() {
        let u = Matrix::from([[1., 2., 0.], [4., 3., -1.]]);
        let v = Matrix::from([[5., 1.], [2., 3.], [3., 4.]]);
        assert_eq!(
            v.mul_mat(&u),
            Matrix::from([[9., 13., -1.], [14., 13., -3.], [19., 18., -4.]])
        );
    }

    #[test]
    fn mul_mat6() {
        let u = Matrix::from([
            [Complex::from(1.), Complex::from(2.), Complex::from(0.)],
            [Complex::from(4.), Complex::from(3.), Complex::from(-1.)],
        ]);
        let v = Matrix::from([
            [Complex::from(5.), Complex::from(1.)],
            [Complex::from(2.), Complex::from(3.)],
            [Complex::from(3.), Complex::from(4.)],
        ]);
        assert_eq!(
            v.mul_mat(&u),
            Matrix::from([
                [Complex::from(9.), Complex::from(13.), Complex::from(-1.)],
                [Complex::from(14.), Complex::from(13.), Complex::from(-3.)],
                [Complex::from(19.), Complex::from(18.), Complex::from(-4.)]
            ])
        );
    }
}
