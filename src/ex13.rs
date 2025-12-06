use crate::num::Num;

use crate::matrix::Matrix;

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    pub fn rank(&self) -> usize {
        let mut ech = self.clone();
        ech.echelon(&mut K::one(), &mut Matrix::id())
            .reduce(&mut Matrix::id());
        ech.row_iter().filter(|row| !row.is_zero()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn rank1() {
        let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        assert_eq!(u.rank(), 3);
    }

    #[test]
    fn rank2() {
        let u = Matrix::from([[1., 2., 0., 0.], [2., 4., 0., 0.], [-1., 2., 1., 1.]]);
        assert_eq!(u.rank(), 2);
    }

    #[test]
    fn rank3() {
        let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.], [21., 18., 7.]]);
        assert_eq!(u.rank(), 3);
    }

    #[test]
    fn rank4() {
        let u = Matrix::from([
            [Complex::from(8.), Complex::from(5.), Complex::from(-2.)],
            [Complex::from(4.), Complex::from(7.), Complex::from(20.)],
            [Complex::from(7.), Complex::from(6.), Complex::from(1.)],
            [Complex::from(21.), Complex::from(18.), Complex::from(7.)],
        ]);
        assert_eq!(u.rank(), 3);
    }

    #[test]
    fn rank5() {
        let u = Matrix::from([
            [
                Complex::from((8., 1.)),
                Complex::from(5.),
                Complex::from(-2.),
            ],
            [
                Complex::from((1., 1.)),
                Complex::from(7.),
                Complex::from(20.),
            ],
            [Complex::from(7.), Complex::from(6.), Complex::from(1.)],
            [Complex::from(21.), Complex::from(18.), Complex::from(7.)],
        ]);
        assert_eq!(u.rank(), 3);
    }
}
