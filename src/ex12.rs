use crate::num::Num;

use crate::matrix::Matrix;

impl<K: Num, const R: usize> Matrix<K, R, R> {
    pub fn inverse(&self) -> Option<Matrix<K, R, R>> {
        let mut id = Matrix::id();
        let mut ech = self.clone();
        ech.echelon(&mut K::one(), &mut id).reduce(&mut id);
        if ech.row_iter().any(|row| row.is_zero()) {
            None
        } else {
            Some(id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn invert1() {
        let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        assert_eq!(
            u.inverse(),
            Some(Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]))
        );
    }

    #[test]
    fn invert2() {
        let u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
        assert_eq!(
            u.inverse(),
            Some(Matrix::from([[0.5, 0., 0.], [0., 0.5, 0.], [0., 0., 0.5]]))
        );
    }

    #[test]
    fn invert3() {
        let u = Matrix::from([[4., 6.], [1., 3.]]);
        assert_eq!(
            u.inverse(),
            Some(Matrix::from([[0.5, -1.], [-1. / 6., 2. / 3.]]))
        );
    }

    #[test]
    fn invert4() {
        let u = Matrix::from([[1., 2.], [2., 4.]]);
        assert_eq!(u.inverse(), None);
    }

    #[test]
    fn invert5() {
        let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]);
        assert_eq!(
            u.inverse(),
            Some(Matrix::from([
                [0.6494252873563219, 0.09770114942528736, -0.6551724137931034],
                [
                    -0.7816091954022989,
                    -0.12643678160919541,
                    0.9655172413793104
                ],
                [
                    0.14367816091954025,
                    0.07471264367816093,
                    -0.20689655172413796
                ]
            ]))
        );
    }

    #[test]
    fn invert6() {
        let u = Matrix::from([
            [Complex::from(8.), Complex::from(5.), Complex::from(-2.)],
            [Complex::from(4.), Complex::from(7.), Complex::from(20.)],
            [Complex::from(7.), Complex::from(6.), Complex::from(1.)],
        ]);
        assert_eq!(
            u.inverse(),
            Some(Matrix::from([
                [
                    Complex::from(0.6494252873563219),
                    Complex::from(0.09770114942528736),
                    Complex::from(-0.6551724137931034),
                ],
                [
                    Complex::from(-0.7816091954022989),
                    Complex::from(-0.12643678160919541),
                    Complex::from(0.9655172413793104),
                ],
                [
                    Complex::from(0.14367816091954025),
                    Complex::from(0.07471264367816093),
                    Complex::from(-0.20689655172413796),
                ],
            ]))
        );
    }
}
