use crate::num::Num;
use core::fmt;
use std::ops::{Index, IndexMut};

use crate::vector::Vector;

#[derive(Debug, PartialEq, Clone)]
pub struct Matrix<K: Num, const R: usize, const C: usize> {
    values: [Vector<K, C>; R],
}

impl<K: Num, const R: usize, const C: usize> Matrix<K, R, C> {
    pub fn row_iter(&self) -> std::slice::Iter<'_, Vector<K, C>> {
        self.values.iter()
    }

    pub fn row_iter_mut(&mut self) -> std::slice::IterMut<'_, Vector<K, C>> {
        self.values.iter_mut()
    }

    pub fn make_z(&mut self) {
        self.row_iter_mut().for_each(|row| {
            row.iter_mut().for_each(|v| {
                if v.is_zero() {
                    *v = K::zero();
                }
            })
        });
    }

    pub fn zeros() -> Matrix<K, R, C> {
        Matrix::from([[K::zero(); C]; R])
    }
}

impl<K: Num, const R: usize> Matrix<K, R, R> {
    pub fn id() -> Matrix<K, R, R> {
        let mut m = Matrix::from([[K::zero(); R]; R]);
        for i in 0..R {
            m[i][i] = K::one();
        }
        m
    }
}

impl<K: Num, const R: usize, const C: usize> From<[Vector<K, C>; R]> for Matrix<K, R, C> {
    fn from(values: [Vector<K, C>; R]) -> Self {
        Matrix { values }
    }
}

impl<K: Num, const R: usize, const C: usize> From<[[K; C]; R]> for Matrix<K, R, C> {
    fn from(values: [[K; C]; R]) -> Self {
        let vec: [Vector<K, C>; R] = values
            .iter()
            .map(|line| Vector::<K, C>::from(line))
            .collect::<Vec<Vector<K, C>>>()
            .try_into()
            .unwrap();
        Matrix::<K, R, C>::from(vec)
    }
}

impl<K: Num, const R: usize, const C: usize> Index<usize> for Matrix<K, R, C> {
    type Output = Vector<K, C>;
    fn index(&self, index: usize) -> &Self::Output {
        &self.values[index]
    }
}

impl<K: Num, const R: usize, const C: usize> IndexMut<usize> for Matrix<K, R, C> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.values[index]
    }
}

impl<K: Num, const R: usize, const C: usize> fmt::Display for Matrix<K, R, C>
where
    K: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i_row, row) in self.row_iter().enumerate() {
            // write!(f, "[")?;
            for (i_val, val) in row.iter().enumerate() {
                if i_val == C - 1 {
                    write!(f, "{:.3}", val)?;
                    // write!(f, "{}]", val)?;
                } else {
                    write!(f, "{:.3}, ", val)?;
                }
            }
            if i_row != R - 1 {
                write!(f, "\n")?;
            }
        }
        Ok(())
    }
}
