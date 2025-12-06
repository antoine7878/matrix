use crate::num::Num;

use crate::matrix::Matrix;

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    #[allow(dead_code)]
    pub fn transpose(&self) -> Matrix<K, C, R> {
        let mut arr = [[K::zero(); R]; C];
        for i in 0..R {
            for j in 0..C {
                arr[j][i] = self[i][j];
            }
        }
        Matrix::from(arr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn trans1() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(u.transpose(), Matrix::from([[1., 0.], [0., 1.]]));
    }

    #[test]
    fn trans2() {
        let u = Matrix::from([[1., 2.], [3., 4.]]);
        assert_eq!(u.transpose(), Matrix::from([[1., 3.], [2., 4.]]));
    }

    #[test]
    fn trans3() {
        let u = Matrix::from([[1., 2.], [3., 4.], [5., 6.]]);
        assert_eq!(
            u.transpose(),
            Matrix::from([[1.0, 3.0, 5.0], [2.0, 4.0, 6.0]])
        );
    }

    #[test]
    fn trans4() {
        let u = Matrix::from([[1.0, 3.0, 5.0], [2.0, 4.0, 6.0]]);
        assert_eq!(u.transpose(), Matrix::from([[1., 2.], [3., 4.], [5., 6.]]));
    }

    #[test]
    fn trans5() {
        let u = Matrix::from([
            [Complex::from(1.0), Complex::from(3.0), Complex::from(5.0)],
            [Complex::from(2.0), Complex::from(4.0), Complex::from(6.0)],
        ]);
        assert_eq!(
            u.transpose(),
            Matrix::from([
                [Complex::from(1.), Complex::from(2.)],
                [Complex::from(3.), Complex::from(4.)],
                [Complex::from(5.), Complex::from(6.)],
            ])
        );
    }
}
