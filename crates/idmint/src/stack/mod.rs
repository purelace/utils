#![cfg(feature = "stack")]

use as_guard::AsGuard;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "partial_ord", derive(PartialOrd, Ord))]
#[cfg_attr(feature = "partial_eq", derive(PartialEq, Eq))]
#[cfg_attr(feature = "hash", derive(Hash))]
pub struct StackMint {
    next: u8,
    returned: u8,
    bytes: [u8; 32],
}

#[cfg_attr(coverage_nightly, coverage(off))]
impl Default for StackMint {
    fn default() -> Self {
        Self::new(0)
    }
}

impl StackMint {
    #[must_use]
    pub fn new(reserved: u8) -> Self {
        let mut instance = Self {
            next: 0,
            returned: 0,
            bytes: [0; 32],
        };

        for _ in 0..reserved {
            let _ = instance.issue();
        }

        instance
    }

    #[must_use]
    pub const fn used(&self) -> u8 {
        self.next - self.returned
    }

    /// Returns the last used value (in the entire range)
    #[must_use]
    pub const fn last(&self) -> u8 {
        self.next.saturating_sub(1)
    }

    #[must_use]
    pub const fn is_value_in_use(&self, value: u8) -> bool {
        self.get_bit(value)
    }

    #[must_use]
    pub fn issue(&mut self) -> Option<u8> {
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

    pub const fn recycle(&mut self, value: u8) {
        if value == self.next || !self.get_bit(value) {
            return;
        }

        if value == self.next - 1 {
            self.next -= 1;
        } else {
            self.unset_bit(value);
            self.returned += 1;
        }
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
