use core::num::NonZeroU8;

use as_guard::AsGuard;

use crate::{Coin, mint::Mint};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct U8Mint {
    next: u8,
    returned: u8,
    reserved: u8,
    bytes: [u8; 32],
}

impl Default for U8Mint {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Mint for U8Mint {
    type Value = u8;
    type Length = u8;

    #[inline]
    fn issue(&mut self) -> Option<Self::Value> {
        if self.returned != 0 {
            return Some(self.get_returned());
        }

        if self.next != u8::MAX {
            let val = self.next;
            self.next += 1;
            self.set_bit(val);
            return Some(val);
        }

        None
    }

    #[inline]
    fn recycle(&mut self, value: Self::Value) {
        if !self.is_value_in_use(&value) {
            return;
        }

        if value < self.reserved {
            return;
        }

        if value == self.next - 1 {
            self.next -= 1;
        } else {
            self.unset_bit(value);
            self.returned += 1;
        }
    }

    #[inline]
    fn used(&self) -> Self::Length {
        self.next - self.returned
    }

    /// Returns the last used value (in the entire range)
    #[inline]
    fn last(&self) -> Self::Value {
        self.next
            .saturating_sub(1)
            .min(self.reserved.saturating_sub(1))
    }

    #[inline]
    fn is_value_in_use(&self, value: &Self::Value) -> bool {
        self.get_bit(*value)
    }
}

impl U8Mint {
    #[must_use]
    pub fn new(reserved: u8) -> Self {
        let mut instance = Self {
            next: 0,
            returned: 0,
            reserved,
            bytes: [0; 32],
        };

        for _ in 0..reserved {
            let _ = instance.issue();
        }

        instance
    }

    fn get_returned(&mut self) -> u8 {
        //// SAFETY: if self.returned is non-zero, then at least one byte is non-zero.
        let (index, bit) = unsafe {
            self.bytes
                .iter()
                .copied()
                .enumerate()
                .find(|(_, byte)| *byte != u8::MAX)
                .map(|(index, byte)| (index.safe_as::<u8>(), byte.trailing_ones().safe_as::<u8>()))
                .unwrap_unchecked()
        };
        let mask = 1 << bit;
        self.bytes[index as usize] |= mask;
        (index * 8) + bit
    }

    const fn get_bit(&self, index: u8) -> bool {
        let byte_index = index / 8;
        let offset = index - byte_index * 8;
        (self.bytes[byte_index as usize] >> offset) & 1 == 1
    }

    const fn get_index_and_mask(&self, value: u8) -> (u8, u8) {
        let byte_index = value / 8;
        let offset = value - byte_index * 8;
        let mask = 1 << offset;
        (byte_index, mask)
    }

    const fn set_bit(&mut self, value: u8) {
        let (index, mask) = self.get_index_and_mask(value);
        self.bytes[index as usize] |= mask;
    }

    const fn unset_bit(&mut self, value: u8) {
        let (index, mask) = self.get_index_and_mask(value);
        self.bytes[index as usize] &= !mask;
    }
}

impl Coin for u8 {
    type Mint = U8Mint;

    fn new(value: <Self::Mint as Mint>::Value) -> Option<Self> {
        Some(value)
    }

    fn as_inner(&self) -> &<Self::Mint as Mint>::Value {
        self
    }

    fn to_inner(self) -> <Self::Mint as Mint>::Value {
        self
    }
}

pub struct NonZeroU8Mint(U8Mint);
impl NonZeroU8Mint {
    pub fn new(reserved: u8) -> Self {
        Self(U8Mint::new(reserved.saturating_add(1)))
    }
}

impl core::fmt::Debug for NonZeroU8Mint {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
    }
}

impl Default for NonZeroU8Mint {
    fn default() -> Self {
        Self(U8Mint::new(1))
    }
}

impl Mint for NonZeroU8Mint {
    type Value = NonZeroU8;
    type Length = u8;

    #[inline]
    fn issue(&mut self) -> Option<Self::Value> {
        // SAFETY: 0 is reserved value
        unsafe { Some(NonZeroU8::new_unchecked(self.0.issue()?)) }
    }

    #[inline]
    fn recycle(&mut self, value: Self::Value) {
        self.0.recycle(value.get());
    }

    #[inline]
    fn used(&self) -> Self::Length {
        self.0.used()
    }

    #[inline]
    fn last(&self) -> Self::Value {
        // SAFETY: 0 is reserved value
        unsafe { NonZeroU8::new_unchecked(self.0.last()) }
    }

    #[inline]
    fn is_value_in_use(&self, value: &Self::Value) -> bool {
        self.0.is_value_in_use(&value.get())
    }
}

impl Coin for NonZeroU8 {
    type Mint = NonZeroU8Mint;

    fn new(value: <Self::Mint as Mint>::Value) -> Option<Self> {
        Some(value)
    }

    fn as_inner(&self) -> &<Self::Mint as Mint>::Value {
        self
    }

    fn to_inner(self) -> <Self::Mint as Mint>::Value {
        self
    }
}
