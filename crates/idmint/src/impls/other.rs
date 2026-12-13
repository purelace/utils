#![cfg(feature = "heap")]

extern crate alloc;

use core::hash::Hash;
use core::ops::{AddAssign, SubAssign};

use indexmap::IndexSet;
use num_traits::{PrimInt, Unsigned};

use crate::Mint;

pub trait Num: PrimInt + AddAssign + SubAssign + Clone + PartialEq + Unsigned + Hash {}

impl Num for u8 {}
impl Num for u16 {}
impl Num for u32 {}
impl Num for u64 {}
impl Num for u128 {}
impl Num for usize {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeapMint<V: Num> {
    next: V,
    returned: IndexSet<V>,
}

impl<V: Num> Default for HeapMint<V> {
    fn default() -> Self {
        Self::new(V::zero())
    }
}

impl<V: Num> Mint for HeapMint<V> {
    type Value = V;
    type Length = V;

    #[inline]
    fn issue(&mut self) -> Option<Self::Value> {
        if !self.returned.is_empty() {
            // SAFETY: if self.returned is non-zero, then at least one byte is non-zero.
            let first = unsafe { *self.returned.first().unwrap_unchecked() };
            self.returned.shift_remove(&first);
            return Some(first);
        }

        if self.next != V::max_value() {
            let val = self.next;
            self.next += V::one();
            return Some(val);
        }

        None
    }

    #[inline]
    fn recycle(&mut self, value: Self::Value) {
        if value == self.next || self.is_returned(value) {
            return;
        }

        if value == self.next - V::one() {
            self.next -= V::one();
        } else {
            self.add_to_returned(value);
        }
    }

    #[inline]
    fn used(&self) -> Self::Length {
        self.next - unsafe { V::from(self.returned.len()).unwrap_unchecked() }
    }

    /// Returns the last used value (in the entire range)
    #[inline]
    fn last(&self) -> Option<Self::Value> {
        self.next.checked_sub(&V::one())
    }

    #[inline]
    fn is_value_in_use(&self, value: &Self::Value) -> bool {
        *value < self.next && !self.is_returned(*value)
    }
}

impl<V: Num> HeapMint<V> {
    #[must_use]
    pub fn new(reserved: V) -> Self {
        Self {
            next: reserved,
            returned: IndexSet::new(),
        }
    }

    fn is_returned(&self, value: V) -> bool {
        self.returned.contains(&value)
    }

    fn add_to_returned(&mut self, value: V) {
        self.returned.insert_sorted(value);
    }
}
