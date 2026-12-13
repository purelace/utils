#![cfg_attr(coverage_nightly, feature(coverage_attribute))]
#![no_std]

pub mod impls;
mod mint;

pub use mint::*;
