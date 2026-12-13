use ch09_traits_generics::*;
use std::f64::consts::PI;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn reactance_works() {
    let w = 2.0 * PI * 1000.0;
    assert!(near(Resistor(100.0).reactance(1000.0), 0.0));
    assert!(near(Inductor(10e-3).reactance(1000.0), w * 10e-3));
    assert!(near(Capacitor(1e-6).reactance(1000.0), -1.0 / (w * 1e-6)));
}

#[test]
fn symbols_and_default_method() {
    assert_eq!(Resistor(1.0).symbol(), "R");
    assert_eq!(Inductor(1.0).symbol(), "L");
    assert_eq!(Capacitor(1.0).symbol(), "C");
    assert_eq!(Inductor(10e-3).describe(1000.0), "L: 62.83 Ω");
}

#[test]
fn total_reactance_resonance() {
    // 選 L、C 使 1 kHz 時諧振：XL + XC = 0
    let l = 10e-3;
    let c = 1.0 / ((2.0 * PI * 1000.0_f64).powi(2) * l);
    let parts: Vec<Box<dyn Component>> = vec![
        Box::new(Resistor(50.0)),
        Box::new(Inductor(l)),
        Box::new(Capacitor(c)),
    ];
    assert!(
        near(total_reactance(&parts, 1000.0), 0.0),
        "諧振時總電抗應該是 0"
    );
    assert!(
        total_reactance(&parts, 2000.0) > 0.0,
        "高於諧振頻率時呈電感性"
    );
    assert!(
        total_reactance(&parts, 500.0) < 0.0,
        "低於諧振頻率時呈電容性"
    );
    assert_eq!(total_reactance(&[], 1000.0), 0.0);
}

#[test]
fn largest_is_generic() {
    assert_eq!(largest(&[3, 17, 8]), Some(17));
    assert_eq!(largest(&[3.3, 5.0, 1.8]), Some(5.0));
    assert_eq!(largest(&['a', 'z', 'm']), Some('z'));
    assert_eq!(largest::<u8>(&[]), None);
}
