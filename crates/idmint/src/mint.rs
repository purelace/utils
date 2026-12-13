pub trait Mint {
    type Value;
    type Length;
    fn issue(&mut self) -> Option<Self::Value>;
    fn recycle(&mut self, value: Self::Value);
    fn used(&self) -> Self::Length;
    fn last(&self) -> Option<Self::Value>;
    fn is_value_in_use(&self, value: &Self::Value) -> bool;
}

pub trait Coin: Sized {
    type Mint: Mint;
    fn new(value: <Self::Mint as Mint>::Value) -> Option<Self>;
    fn as_inner(&self) -> &<Self::Mint as Mint>::Value;
    fn to_inner(self) -> <Self::Mint as Mint>::Value;
}

#[derive(Debug)]
pub struct IdMint<C: Coin> {
    inner: C::Mint,
}

impl<C: Coin<Mint: Default>> Default for IdMint<C> {
    fn default() -> Self {
        Self {
            inner: C::Mint::default(),
        }
    }
}

impl<C: Coin<Mint: Clone>> Clone for IdMint<C> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<C: Coin<Mint: PartialEq>> PartialEq for IdMint<C> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl<C: Coin> IdMint<C> {
    pub const fn new(mint: C::Mint) -> Self {
        Self { inner: mint }
    }

    pub fn issue(&mut self) -> Option<C> {
        C::new(self.inner.issue()?)
    }

    pub fn recycle(&mut self, value: C) {
        self.inner.recycle(value.to_inner());
    }

    pub fn used(&self) -> <C::Mint as Mint>::Length {
        self.inner.used()
    }

    pub fn last(&self) -> Option<C> {
        C::new(self.inner.last()?)
    }

    pub fn is_value_in_use(&self, value: &C) -> bool {
        self.inner.is_value_in_use(value.as_inner())
    }
}
