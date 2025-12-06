use crate::num::Num;

use crate::matrix::Matrix;
impl<K: Num, const R: usize> Matrix<K, R, R> {
    pub fn determinant(&self) -> K {
        let mut pola = K::one();
        let mut cpy = self.clone();
        cpy.echelon(&mut pola, &mut Matrix::id());
        pola * (0..R).map(|i| cpy[i][i]).product()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn det1() {
        let u = Matrix::from([[1., -1.], [-1., 1.]]);
        assert_eq!(u.determinant(), 0.);
    }

    #[test]
    fn det2() {
        let u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
        assert_eq!(u.determinant(), 8.);
    }

    #[test]
    fn det3() {
        let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]);
        assert_eq!(u.determinant(), -174.);
    }

    #[test]
    fn det4() {
        let u = Matrix::from([
            [8., 5., -2., 4.],
            [4., 2.5, 20., 4.],
            [8., 5., 1., 4.],
            [28., -4., 17., 1.],
        ]);
        assert_eq!(u.determinant(), 1032.);
    }

    #[test]
    fn det5() {
        let u = Matrix::from([
            [
                Complex::from(8.),
                Complex::from(5.),
                Complex::from(-2.),
                Complex::from(4.),
            ],
            [
                Complex::from(4.),
                Complex::from(2.5),
                Complex::from(20.),
                Complex::from(4.),
            ],
            [
                Complex::from(8.),
                Complex::from(5.),
                Complex::from(1.),
                Complex::from(4.),
            ],
            [
                Complex::from(28.),
                Complex::from(-4.),
                Complex::from(17.),
                Complex::from(1.),
            ],
        ]);
        assert_eq!(u.determinant(), Complex::from(1032.));
    }
}
