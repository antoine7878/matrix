use crate::num::Num;

use crate::matrix::Matrix;

impl<K: Num, const R: usize> Matrix<K, R, R> {
    pub fn trace(&self) -> K {
        (0..R).map(|i| self[i][i]).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn trace1() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(u.trace(), 2.);
    }

    #[test]
    fn trace2() {
        let u = Matrix::from([[2., -5., 0.], [4., 3., 7.], [-2., 3., 4.]]);
        assert_eq!(u.trace(), 9.);
    }

    #[test]
    fn trace3() {
        let u = Matrix::from([[-2., -8., 4.], [1., -23., 4.], [0., 6., 4.]]);
        assert_eq!(u.trace(), -21.);
    }

    #[test]
    fn trace4() {
        let u = Matrix::from([
            [Complex::from(-2.), Complex::from(-8.), Complex::from(4.)],
            [Complex::from(-1.), Complex::from(-23.), Complex::from(4.)],
            [Complex::from(0.), Complex::from(6.), Complex::from(4.)],
        ]);
        assert_eq!(u.trace(), Complex::from(-21.));
    }
}
