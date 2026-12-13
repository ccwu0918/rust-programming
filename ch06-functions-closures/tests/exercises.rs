use ch06_functions_closures::*;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn divider_works() {
    assert!(near(divider(5.0, 10e3, 10e3).unwrap(), 2.5));
    assert!(near(divider(12.0, 9e3, 3e3).unwrap(), 3.0));
    for (vin, r1, r2) in [(5.0, 0.0, 0.0), (5.0, -1.0, 100.0), (5.0, 100.0, -1.0)] {
        assert!(
            divider(vin, r1, r2).is_err(),
            "divider({vin}, {r1}, {r2}) 應該回傳 Err"
        );
    }
}

#[test]
fn parallel_works() {
    assert!(near(parallel(&[100.0, 100.0]).unwrap(), 50.0));
    assert!(near(parallel(&[1e3, 2e3, 2e3]).unwrap(), 500.0));
    assert!(near(parallel(&[470.0]).unwrap(), 470.0));
    assert!(parallel(&[]).is_err(), "沒有電阻應該回傳 Err");
    assert!(parallel(&[100.0, 0.0]).is_err(), "有 0 Ω 應該回傳 Err");
}

#[test]
fn make_calibrator_works() {
    let f = make_calibrator(1.02, -0.05);
    let g = make_calibrator(2.0, 1.0);
    assert!(near(f(3.3), 3.3 * 1.02 - 0.05));
    assert!(near(g(10.0), 21.0), "兩個閉包要各自記住自己的參數");
    assert!(near(f(0.0), -0.05));
}

#[test]
fn parse_and_scale_works() {
    assert!(near(parse_and_scale(" 3.3 ", 2.0).unwrap(), 6.6));
    assert!(near(parse_and_scale("1e3", 0.001).unwrap(), 1.0));
    assert!(parse_and_scale("3.3V", 1.0).is_err());
}
