use ch11_project_rlc::{Circuit, Complex};
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

fn near_c(a: Complex, b: Complex) -> bool {
    near(a.re, b.re, 1e-9) && near(a.im, b.im, 1e-9)
}

#[test]
fn complex_arithmetic() {
    let a = Complex::new(3.0, 4.0);
    let b = Complex::new(1.0, -2.0);
    assert!(near_c(a + b, Complex::new(4.0, 2.0)), "a + b = {:?}", a + b);
    assert!(near_c(a - b, Complex::new(2.0, 6.0)), "a - b = {:?}", a - b);
    assert!(
        near_c(a * b, Complex::new(11.0, -2.0)),
        "a * b = {:?}",
        a * b
    );
    assert!(
        near_c(a / b, Complex::new(-1.0, 2.0)),
        "a / b = {:?}",
        a / b
    );
    assert!(near_c((a / b) * b, a), "(a / b) * b 應該等於 a");
    assert!(near(a.abs(), 5.0, 1e-12));
    assert!(near(Complex::new(0.0, 1.0).arg(), PI / 2.0, 1e-12));
}

fn circuit() -> Circuit {
    Circuit::new(10.0, 10e-3, 1e-6).expect("合理的元件值應該建立成功")
}

#[test]
fn new_checks_values() {
    circuit();
    for (r, l, c) in [
        (-1.0, 1.0, 1.0),
        (1.0, 0.0, 1.0),
        (1.0, 1.0, 0.0),
        (1.0, -1.0, 1.0),
    ] {
        assert!(
            Circuit::new(r, l, c).is_err(),
            "Circuit::new({r}, {l}, {c}) 應該回傳 Err"
        );
    }
}

#[test]
fn resonance() {
    let c = circuit();
    let f0 = c.resonant_freq();
    assert!(near(f0, 1591.549430918953, 1e-9), "resonant_freq = {f0}");
    let z = c.impedance(f0);
    assert!(
        near(z.re, 10.0, 1e-9) && z.im.abs() < 1e-6,
        "諧振時阻抗應該是 10+0j，實際 {z:?}"
    );
    assert!(near(c.q_factor(), 10.0, 1e-9));
    assert!(
        near(c.current(10.0, f0).abs(), 1.0, 1e-9),
        "諧振時 10 V 的電流應該是 1 A"
    );
}

#[test]
fn off_resonance() {
    let c = circuit();
    let w = 2.0 * PI * 1000.0;
    assert!(near_c(
        c.impedance(1000.0),
        Complex::new(10.0, w * 10e-3 - 1.0 / (w * 1e-6))
    ));
    assert!(c.impedance(100.0).im < 0.0, "低於諧振頻率應該呈電容性");
    assert!(c.impedance(10000.0).im > 0.0, "高於諧振頻率應該呈電感性");
}

#[test]
fn sweep_log_scale() {
    let c = circuit();
    let pts = c.sweep(10.0, 10.0, 1000.0, 3);
    assert_eq!(pts.len(), 3);
    for (p, want) in pts.iter().zip([10.0, 100.0, 1000.0]) {
        assert!(near(p.freq, want, 1e-9), "頻率 {} 應該是 {want}", p.freq);
        assert!(near(p.i_mag, c.current(10.0, want).abs(), 1e-9));
    }
    let f0 = c.resonant_freq();
    let wide = c.sweep(10.0, f0 / 10.0, f0 * 10.0, 41);
    let best = wide
        .iter()
        .max_by(|a, b| a.i_mag.total_cmp(&b.i_mag))
        .unwrap();
    assert!(
        near(best.freq, f0, 1e-6),
        "最大電流應該出現在諧振頻率，實際 {}",
        best.freq
    );
}
