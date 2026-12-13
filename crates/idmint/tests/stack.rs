use idmint::{IdMint, impls::U8Mint};

#[test]
fn issue_and_recycle_last() {
    let mut mint = IdMint::<u8>::default();
    assert_eq!(mint.last(), Some(0));
    assert_eq!(mint.issue(), Some(0));
    assert_eq!(mint.issue(), Some(1));
    assert_eq!(mint.last(), Some(1));
    mint.recycle(1);
    mint.recycle(0);
    assert_eq!(mint.last(), Some(0));
}

#[test]
fn issue_and_recycle_middle() {
    let mut mint = IdMint::<u8>::new(U8Mint::new(1));
    assert_eq!(mint.issue(), Some(1));
    assert_eq!(mint.issue(), Some(2));
    assert_eq!(mint.issue(), Some(3));

    assert_eq!(mint.used(), 4); // 3 + Reserved
    mint.recycle(2);

    assert_eq!(mint.used(), 3); // [0, 1, _, 3]
    assert!(mint.is_value_in_use(&0));
    assert!(mint.is_value_in_use(&1));
    assert!(!mint.is_value_in_use(&2)); // Recycled
    assert!(mint.is_value_in_use(&3));

    assert_eq!(mint.issue(), Some(2));
}

#[test]
fn reserve() {
    // Reserved: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] (10 elements)
    let mint = IdMint::<u8>::new(U8Mint::new(10));
    assert_eq!(mint.last(), Some(9));
}

#[test]
fn overflow() {
    let mut mint = IdMint::<u8>::new(U8Mint::new(u8::MAX));
    assert_eq!(mint.issue(), None);
}

#[test]
fn recycle_recycled_last() {
    let mut mint = IdMint::<u8>::new(U8Mint::new(1));
    let _ = mint.issue();
    let v1 = mint.issue().unwrap();

    assert_eq!(v1, 2);

    mint.recycle(v1);

    let mint_clone = mint.clone();

    mint.recycle(v1);

    assert_ne!(mint, mint_clone);
}

#[test]
fn recycle_recycled_middle() {
    let mut mint = IdMint::<u8>::new(U8Mint::new(1));
    let _ = mint.issue();
    let v1 = mint.issue().unwrap();
    let _ = mint.issue();

    mint.recycle(v1);

    let mint_clone = mint.clone();

    mint.recycle(v1);

    assert_eq!(mint, mint_clone);
}

#[test]
fn get_bit_shift_overflow_issue() {
    let mint = IdMint::<u8>::new(U8Mint::new(32));
    // 0.1-0.2 versions will panic at value more than 7
    for i in 0..32 {
        assert!(mint.is_value_in_use(&i));
    }
}

#[test]
fn set_bit_shift_overflow_issue() {
    let mut mint = IdMint::<u8>::default();
    for i in 0..32 {
        assert_eq!(mint.issue(), Some(i));
    }

    // Recycle an every even value
    // 0.1 - 0.2.1 versions will panic at value more than 7
    for i in (0..32).filter(|v| v % 2 == 0) {
        mint.recycle(i);
    }
}

#[test]
fn unset_middle() {
    let mut mint = IdMint::<u8>::new(U8Mint::new(1));
    let id0 = mint.issue().unwrap();
    let id1 = mint.issue().unwrap();
    let id2 = mint.issue().unwrap();
    mint.recycle(id0);
    let id3 = mint.issue().unwrap();

    assert_eq!(id1, 2);
    assert_eq!(id2, 3);
    assert_eq!(id3, 1);
}

#[test]
fn recycle_reserved() {
    let mut mint = IdMint::<u8>::new(U8Mint::new(3));
    assert_eq!(mint.issue(), Some(3));
    assert_eq!(mint.used(), 4);
    mint.recycle(0);
    mint.recycle(1);
    mint.recycle(2);

    assert_eq!(mint.used(), 4);
    mint.recycle(3);
    assert_eq!(mint.used(), 3);
    assert_eq!(mint.last(), Some(2));
}
