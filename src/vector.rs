use crate::num::Num;
use core::fmt;
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq)]
pub struct Vector<K: Num, const N: usize> {
    values: [K; N],
}

impl<K: Num, const N: usize> Vector<K, N> {
    pub fn iter(&self) -> std::slice::Iter<'_, K> {
        self.values.iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, K> {
        self.values.iter_mut()
    }

    pub fn is_zero(&self) -> bool {
        self.iter().all(|&v| v == K::zero())
    }

    pub fn make_z(&mut self) {
        self.iter_mut().for_each(|v| {
            if v.is_zero() {
                *v = K::zero();
            }
        });
    }

    pub fn zeros() -> Vector<K, N> {
        Vector::from([K::zero(); N])
    }
}

impl<K: Num, const N: usize> IndexMut<usize> for Vector<K, N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.values[index]
    }
}

impl<K: Num, const N: usize> From<[K; N]> for Vector<K, N> {
    fn from(values: [K; N]) -> Self {
        let mut res = Vector { values };
        res.make_z();
        res
    }
}

impl<K: Num, const N: usize> From<&[K; N]> for Vector<K, N> {
    fn from(values: &[K; N]) -> Self {
        Vector::from(values.clone())
    }
}

impl<K: Num, const N: usize> From<&Self> for Vector<K, N> {
    fn from(other: &Self) -> Self {
        Vector::from(other.values)
    }
}

impl<K: Num, const N: usize> Index<usize> for Vector<K, N> {
    type Output = K;
    fn index(&self, index: usize) -> &Self::Output {
        &self.values[index]
    }
}

impl<K: Num, const N: usize> fmt::Display for Vector<K, N>
where
    K: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i_val, val) in self.iter().enumerate() {
            write!(f, "[{}]", val)?;
            if i_val != N - 1 {
                write!(f, "\n")?;
            }
        }
        Ok(())
    }
}
