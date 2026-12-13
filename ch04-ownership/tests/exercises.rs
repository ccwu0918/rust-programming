use ch04_ownership::*;

#[test]
fn swap_works() {
    let (mut a, mut b) = (3, 7);
    swap(&mut a, &mut b);
    assert_eq!((a, b), (7, 3));
}

#[test]
fn calibrate_works() {
    let mut v = 3.2;
    calibrate(&mut v, 0.1);
    assert!((v - 3.3).abs() < 1e-9, "calibrate 後 v = {v}，應該是 3.3");
}

#[test]
fn calibrate_all_works() {
    let mut values = vec![1.0, 2.0, 3.0];
    calibrate_all(&mut values, -0.5);
    assert_eq!(values, [0.5, 1.5, 2.5]);

    let mut arr = [10.0; 3];
    calibrate_all(&mut arr[1..], 1.0); // 只修改後兩個
    assert_eq!(arr, [10.0, 11.0, 11.0]);
}

#[test]
fn larger_returns_the_argument() {
    let (a, b) = (3.3, 5.0);
    assert!(
        std::ptr::eq(larger(&a, &b), &b),
        "larger(&3.3, &5.0) 應該回傳 &b"
    );
    assert!(
        std::ptr::eq(larger(&b, &a), &b),
        "larger(&5.0, &3.3) 應該回傳第一個參數"
    );
    let (c, d) = (1.0, 1.0);
    assert!(std::ptr::eq(larger(&c, &d), &c), "相等時應該回傳第一個參數");
}

#[test]
fn append_label_works() {
    assert_eq!(append_label(String::from("電壓"), "V"), "電壓 (V)");
    assert_eq!(append_label(String::new(), "Ω"), " (Ω)");
}
