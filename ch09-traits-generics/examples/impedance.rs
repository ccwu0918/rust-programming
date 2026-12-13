//! R、L、C 的交流阻抗：trait 取代抽象類別，Box<dyn Trait> 取代基底類別指標。
//!
//! cargo run -p ch09-traits-generics --example impedance

use std::f64::consts::PI;
use std::fmt;

/// 所有被動元件的共同行為
trait Component: fmt::Display {
    /// 電阻部分（Ω）
    fn resistance(&self) -> f64 {
        0.0 // 預設實作：電感、電容視為理想元件
    }
    /// 電抗部分（Ω），電感為正、電容為負
    fn reactance(&self, freq: f64) -> f64;
}

struct Resistor(f64);
struct Inductor(f64);
struct Capacitor(f64);

impl Component for Resistor {
    fn resistance(&self) -> f64 {
        self.0 // 覆寫預設實作
    }
    fn reactance(&self, _freq: f64) -> f64 {
        0.0
    }
}

impl Component for Inductor {
    fn reactance(&self, freq: f64) -> f64 {
        2.0 * PI * freq * self.0
    }
}

impl Component for Capacitor {
    fn reactance(&self, freq: f64) -> f64 {
        -1.0 / (2.0 * PI * freq * self.0)
    }
}

impl fmt::Display for Resistor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "R={}Ω", self.0)
    }
}
impl fmt::Display for Inductor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "L={}H", self.0)
    }
}
impl fmt::Display for Capacitor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "C={:e}F", self.0)
    }
}

/// 泛型（靜態分派）：編譯時為每種元件各產生一份
fn show<T: Component>(c: &T, freq: f64) {
    println!("  {c} 在 {freq} Hz：X = {:.2} Ω", c.reactance(freq));
}

fn main() {
    // trait 物件（動態分派）：不同型態放進同一個 Vec
    let parts: Vec<Box<dyn Component>> = vec![
        Box::new(Resistor(100.0)),
        Box::new(Inductor(10e-3)),
        Box::new(Capacitor(1e-6)),
    ];

    for freq in [60.0, 1e3, 10e3] {
        println!("── f = {freq} Hz ──");
        let r: f64 = parts.iter().map(|p| p.resistance()).sum();
        let x: f64 = parts.iter().map(|p| p.reactance(freq)).sum();
        for p in &parts {
            println!(
                "  {p:<10} R = {:7.2}  X = {:+10.2}",
                p.resistance(),
                p.reactance(freq)
            );
        }
        let mag = (r * r + x * x).sqrt();
        let phase = x.atan2(r).to_degrees();
        println!("  串聯總阻抗 |Z| = {mag:.2} Ω，相角 {phase:.1}°");
    }

    println!("\n泛型函式：");
    show(&Inductor(10e-3), 50.0);
    show(&Capacitor(100e-6), 50.0);
}
