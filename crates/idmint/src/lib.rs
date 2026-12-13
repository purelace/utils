#![cfg_attr(coverage_nightly, feature(coverage_attribute))]
#![no_std]

pub mod impls;
mod mint;

pub use mint::*;

#[macro_export]
macro_rules! impl_coin_self {
    ($ident:ident, $mint:path) => {
        impl $crate::Coin for $ident {
            type Mint = $mint;

            #[inline]
            fn new(value: <Self::Mint as $crate::Mint>::Value) -> Option<Self> {
                Some(value)
            }

            #[inline]
            fn as_inner(&self) -> &<Self::Mint as $crate::Mint>::Value {
                self
            }

            #[inline]
            fn to_inner(self) -> <Self::Mint as $crate::Mint>::Value {
                self
            }
        }
    };
}
