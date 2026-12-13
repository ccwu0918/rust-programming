use ch01_types_operators::*;

#[test]
fn current_works() {
    for (v, r, want) in [
        (12.0, 470.0, 12.0 / 470.0),
        (5.0, 1000.0, 0.005),
        (3.3, 330.0, 0.01),
    ] {
        let got = current(v, r);
        assert!(
            (got - want).abs() < 1e-12,
            "current({v}, {r}) = {got}，應該是 {want}"
        );
    }
}

#[test]
fn set_bit_works() {
    assert_eq!(set_bit(0b0000_0001, 3), 0b0000_1001);
    assert_eq!(set_bit(0b0000_0000, 7), 0b1000_0000);
    assert_eq!(set_bit(0b1111_1111, 0), 0b1111_1111);
}

#[test]
fn clear_bit_works() {
    assert_eq!(clear_bit(0b0000_1001, 3), 0b0000_0001);
    assert_eq!(clear_bit(0b1111_1111, 7), 0b0111_1111);
    assert_eq!(clear_bit(0b0000_0000, 2), 0b0000_0000);
}

#[test]
fn test_bit_works() {
    let reg = 0b1010_0101;
    let want = [true, false, true, false, false, true, false, true];
    for (n, &w) in want.iter().enumerate() {
        assert_eq!(test_bit(reg, n as u32), w, "test_bit({reg:08b}, {n})");
    }
}

#[test]
fn average_u8_no_overflow() {
    assert_eq!(average_u8(&[250, 250, 250]), 250);
    assert_eq!(average_u8(&[255, 255, 254]), 254);
    assert_eq!(average_u8(&[1, 2]), 1);
    assert_eq!(average_u8(&[]), 0);
}
