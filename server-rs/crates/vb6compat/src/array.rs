//! Arrays con límites declarados (`Dim a(1 To 25)`), como en VB6.
//!
//! El acceso fuera de rango devuelve `VbError::SubscriptOutOfRange` (error 9) con
//! [`VbArray::get`]/[`VbArray::get_mut`]; la indexación con `[]` entra en pánico, y sólo debe
//! usarse cuando el índice ya fue validado.

use crate::error::{VbError, VbResult};
use std::ops::{Index, IndexMut};

/// Array 1-D con límite inferior arbitrario.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VbArray<T> {
    lbound: i32,
    data: Vec<T>,
}

impl<T: Default + Clone> VbArray<T> {
    /// `Dim a(lbound To ubound)` con valores por defecto. Si `ubound < lbound` queda vacío.
    pub fn new(lbound: i32, ubound: i32) -> Self {
        let n = (ubound - lbound + 1).max(0) as usize;
        Self {
            lbound,
            data: vec![T::default(); n],
        }
    }

    /// `ReDim Preserve a(lbound To nuevo_ubound)`.
    pub fn redim_preserve(&mut self, ubound: i32) {
        let n = (ubound - self.lbound + 1).max(0) as usize;
        self.data.resize(n, T::default());
    }
}

impl<T> VbArray<T> {
    /// Construye desde un `Vec` con el límite inferior dado.
    pub fn from_vec(lbound: i32, data: Vec<T>) -> Self {
        Self { lbound, data }
    }

    /// `LBound(a)`.
    pub fn lbound(&self) -> i32 {
        self.lbound
    }

    /// `UBound(a)`.
    pub fn ubound(&self) -> i32 {
        self.lbound + self.data.len() as i32 - 1
    }

    /// Cantidad de elementos.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// `true` si no tiene elementos.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn pos(&self, i: i32) -> VbResult<usize> {
        if i < self.lbound || i > self.ubound() {
            Err(VbError::SubscriptOutOfRange)
        } else {
            Ok((i - self.lbound) as usize)
        }
    }

    /// `a(i)` con chequeo de límites (error 9).
    pub fn get(&self, i: i32) -> VbResult<&T> {
        let p = self.pos(i)?;
        Ok(&self.data[p])
    }

    /// `a(i) = ...` con chequeo de límites (error 9).
    pub fn get_mut(&mut self, i: i32) -> VbResult<&mut T> {
        let p = self.pos(i)?;
        Ok(&mut self.data[p])
    }

    /// Iteración en orden de índice (con el índice VB).
    pub fn iter_indexed(&self) -> impl Iterator<Item = (i32, &T)> {
        let lb = self.lbound;
        self.data
            .iter()
            .enumerate()
            .map(move |(k, v)| (lb + k as i32, v))
    }

    /// Slice subyacente.
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    /// Slice mutable subyacente.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.data
    }
}

impl<T> Index<i32> for VbArray<T> {
    type Output = T;
    fn index(&self, i: i32) -> &T {
        self.get(i).expect("VbArray: subíndice fuera del intervalo")
    }
}

impl<T> IndexMut<i32> for VbArray<T> {
    fn index_mut(&mut self, i: i32) -> &mut T {
        self.get_mut(i)
            .expect("VbArray: subíndice fuera del intervalo")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limites_declarados() {
        let mut a: VbArray<i16> = VbArray::new(1, 25);
        assert_eq!(a.lbound(), 1);
        assert_eq!(a.ubound(), 25);
        assert_eq!(a.len(), 25);
        *a.get_mut(25).unwrap() = 7;
        assert_eq!(a[25], 7);
        assert_eq!(a.get(0), Err(VbError::SubscriptOutOfRange));
        assert_eq!(a.get(26), Err(VbError::SubscriptOutOfRange));
        a.redim_preserve(30);
        assert_eq!(a[25], 7);
        assert_eq!(a.ubound(), 30);
        let b: VbArray<u8> = VbArray::new(0, -1);
        assert!(b.is_empty());
        assert_eq!(b.ubound(), -1);
        let idx: Vec<i32> = VbArray::<u8>::new(2, 4)
            .iter_indexed()
            .map(|(i, _)| i)
            .collect();
        assert_eq!(idx, vec![2, 3, 4]);
    }
}
