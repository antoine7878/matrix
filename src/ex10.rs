use std::cmp::Ordering;

use crate::num::Num;

use crate::matrix::Matrix;

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    pub fn row_echelon(&self) -> Matrix<K, R, C> {
        let mut a = self.clone();
        a.echelon(&mut K::one(), &mut Matrix::id())
            .reduce(&mut Matrix::id());
        a
    }

    fn swap_rows(&mut self, row1: usize, row2: usize) {
        let tmp = self[row1].clone();
        self[row1] = self[row2].clone();
        self[row2] = tmp;
        self[row1].make_z();
        self[row2].make_z();
    }

    fn scl_row(&mut self, row: usize, factor: K) {
        self[row].scl(factor).make_z();
    }

    fn cbn_row(&mut self, dst: usize, src: usize, factor: K) {
        let mut tmp = self[src].clone();
        let tmp = tmp.scl(factor);
        self[dst].add(&tmp).make_z();
    }

    pub fn echelon(&mut self, polarity: &mut K, clone: &mut Matrix<K, R, R>) -> &mut Self {
        let mut piv_row: usize = 0;
        let mut piv_col: usize = 0;
        *polarity = K::one();

        while piv_row < R && piv_col < C {
            let i_max = (piv_row..R)
                .max_by(|&x, &y| {
                    let ax = self[x][piv_col].abs();
                    let ay = self[y][piv_col].abs();
                    ax.partial_cmp(&ay).unwrap_or(Ordering::Equal)
                })
                .unwrap();

            if self[i_max][piv_col] == K::zero() {
                piv_col += 1;
            } else {
                if i_max != piv_row {
                    *polarity = -*polarity;
                    self.swap_rows(piv_row, i_max);
                    clone.swap_rows(piv_row, i_max);
                }
                for i in (piv_row + 1)..R {
                    let f = -self[i][piv_col] / self[piv_row][piv_col];
                    self.cbn_row(i, piv_row, f);
                    clone.cbn_row(i, piv_row, f);
                }
                piv_row += 1;
                piv_col += 1;
            }
        }
        self
    }

    pub fn reduce(&mut self, clone: &mut Matrix<K, R, R>) -> &mut Self {
        for row in (0..R).rev() {
            let mut piv_col: usize = 0;
            while piv_col != C {
                if self[row.try_into().unwrap()][piv_col] != K::zero() {
                    break;
                }
                piv_col += 1;
            }

            if piv_col == C {
                continue;
            }

            let f = K::one() / self[row.try_into().unwrap()][piv_col];
            self.scl_row(row, f);
            clone.scl_row(row, f);
            for i in (0..row).rev() {
                let f = -self[i][piv_col];
                self.cbn_row(i, row, f);
                clone.cbn_row(i, row, f);
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::Complex;

    #[test]
    fn row_echelon1() {
        let u = Matrix::from([[1., 0.], [0., 1.]]);
        assert_eq!(u.row_echelon(), Matrix::from([[1., 0.], [0., 1.]]));
    }

    #[test]
    fn row_echelon2() {
        let u = Matrix::from([[1., 2.], [3., 4.]]);
        assert_eq!(u.row_echelon(), Matrix::from([[1., 0.], [0., 1.]]));
    }

    #[test]
    fn row_echelon3() {
        let u = Matrix::from([[1., 2.], [2., 4.]]);
        assert_eq!(u.row_echelon(), Matrix::from([[1., 2.], [0., 0.]]));
    }

    #[test]
    fn row_echelon4() {
        let u = Matrix::from([
            [8., 5., -2., 4., 28.],
            [4., 2.5, 20., 4., -4.],
            [8., 5., 1., 4., 17.],
        ]);
        assert_eq!(
            u.row_echelon(),
            Matrix::from([
                [1.0, 0.625, 0.0, 0.0, -12.166666666666666],
                [0.0, 0.0, 1.0, 0.0, -3.6666666666666665],
                [0.0, 0.0, 0.0, 1.0, 29.5]
            ])
        );
    }

    #[test]
    fn row_echelon5() {
        let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.], [21., 18., 7.]]);
        assert_eq!(
            u.row_echelon(),
            Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [0., 0., 0.]])
        );
    }

    #[test]
    fn row_echelon6() {
        let u = Matrix::from([
            [
                Complex::from(8.),
                Complex::from(5.),
                Complex::from(-2.),
                Complex::from(4.),
                Complex::from(28.),
            ],
            [
                Complex::from(4.),
                Complex::from(2.5),
                Complex::from(20.),
                Complex::from(4.),
                Complex::from(-4.),
            ],
            [
                Complex::from(8.),
                Complex::from(5.),
                Complex::from(1.),
                Complex::from(4.),
                Complex::from(17.),
            ],
        ]);
        assert_eq!(
            u.row_echelon(),
            Matrix::from([
                [
                    Complex::from(1.0),
                    Complex::from(0.625),
                    Complex::from(0.0),
                    Complex::from(0.0),
                    Complex::from(-12.166666666666666),
                ],
                [
                    Complex::from(0.0),
                    Complex::from(0.0),
                    Complex::from(1.0),
                    Complex::from(0.0),
                    Complex::from(-3.6666666666666665),
                ],
                [
                    Complex::from(0.0),
                    Complex::from(0.0),
                    Complex::from(0.0),
                    Complex::from(1.0),
                    Complex::from(29.5),
                ],
            ])
        );
    }
}
