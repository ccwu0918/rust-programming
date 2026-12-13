// 第 9 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch09-traits-generics
#![allow(unused_variables)]

use crate::{Capacitor, Component, Inductor, Resistor};

// 電抗公式（ω = 2πf，std::f64::consts::PI 是 π）：
//   電阻 X = 0
//   電感 X = ωL
//   電容 X = −1 / (ωC)

impl Component for Resistor {
    fn reactance(&self, freq: f64) -> f64 {
        todo!()
    }
    fn symbol(&self) -> &'static str {
        todo!() // 回傳 "R"
    }
}

impl Component for Inductor {
    fn reactance(&self, freq: f64) -> f64 {
        todo!()
    }
    fn symbol(&self) -> &'static str {
        todo!() // 回傳 "L"
    }
}

impl Component for Capacitor {
    fn reactance(&self, freq: f64) -> f64 {
        todo!()
    }
    fn symbol(&self) -> &'static str {
        todo!() // 回傳 "C"
    }
}

/// 回傳所有元件串聯時在頻率 `freq` 下的總電抗（各電抗相加）。沒有元件時回傳 0。
pub fn total_reactance(parts: &[Box<dyn Component>], freq: f64) -> f64 {
    todo!()
}

/// 泛型函式：回傳切片中最大的值；空切片回傳 `None`。
/// 有多個相同的最大值時，回傳哪一個都可以（值都一樣）。
pub fn largest<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    todo!()
}
