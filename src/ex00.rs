use crate::num::Num;

use crate::matrix::Matrix;
use crate::vector::Vector;

impl<K: Num, const N: usize> Vector<K, N> {
    pub fn add(&mut self, rhs: &Self) -> &mut Self {
        self.iter_mut()
            .zip(rhs.iter())
            .for_each(|(v1, &v2)| *v1 = *v1 + v2);
        self
    }
}

impl<K: Num, const N: usize> Vector<K, N> {
    pub fn sub(&mut self, rhs: &Self) -> &mut Self {
        self.iter_mut()
            .zip(rhs.iter())
            .for_each(|(v1, &v2)| *v1 = *v1 - v2);
        self
    }
}

impl<K: Num, const N: usize> Vector<K, N> {
    pub fn scl(&mut self, value: K) -> &mut Self {
        self.iter_mut().for_each(|v1| *v1 = *v1 * value);
        self
    }
}

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    pub fn add(&mut self, rhs: &Self) -> &mut Self {
        self.row_iter_mut()
            .zip(rhs.row_iter())
            .for_each(|(r1, r2)| {
                r1.add(r2);
            });
        self
    }
}

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    pub fn sub(&mut self, rhs: &Self) -> &mut Self {
        self.row_iter_mut()
            .zip(rhs.row_iter())
            .for_each(|(r1, r2)| {
                r1.sub(r2);
            });
        self
    }
}

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    pub fn scl(&mut self, value: K) -> &mut Self {
        self.row_iter_mut().for_each(|r1| {
            r1.scl(value);
        });
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn add_vec() {
        let mut u = Vector::from([
            Complex::from((1., 2.)),
            Complex::from(2.),
            Complex::from(3.),
        ]);
        let v = Vector::from([
            Complex::from((2., 2.)),
            Complex::from(2.),
            Complex::from(3.),
        ]);
        u.add(&v);
        assert_eq!(
            u,
            Vector::from([
                Complex::from((3., 4.)),
                Complex::from(4.),
                Complex::from(6.)
            ])
        );
    }

    #[test]
    fn sub_vec() {
        let mut u = Vector::from([1., 2., 3.]);
        let v = Vector::from([2., 4., 5.]);
        u.sub(&v);
        assert_eq!(u, Vector::from([-1., -2., -2.]));
    }

    #[test]
    fn scl_vec() {
        let mut u = Vector::from([1., 2., 3.]);
        u.scl(2.);
        assert_eq!(u, Vector::from([2., 4., 6.]));
    }

    #[test]
    fn add_mat() {
        let mut u = Matrix::from([[1., 2.], [3., 4.]]);
        let v = Matrix::from([[7., 4.], [-2., 2.]]);
        u.add(&v);
        assert_eq!(u, Matrix::from([[8., 6.], [1., 6.]]));
    }

    #[test]
    fn sub_mat() {
        let mut u = Matrix::from([[1., 2.], [3., 4.]]);
        let v = Matrix::from([[7., 4.], [-2., 2.]]);
        u.sub(&v);
        assert_eq!(u, Matrix::from([[-6., -2.], [5., 2.]]));
    }

    #[test]
    fn scl_mat() {
        let mut u = Matrix::from([[1., 2.], [3., 4.]]);
        u.scl(2.);
        assert_eq!(u, Matrix::from([[2., 4.], [6., 8.]]));
    }
}
