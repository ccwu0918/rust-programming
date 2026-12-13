// 第 9 章參考解答

use crate::{Capacitor, Component, Inductor, Resistor};
use std::f64::consts::PI;

impl Component for Resistor {
    fn reactance(&self, _freq: f64) -> f64 {
        0.0
    }
    fn symbol(&self) -> &'static str {
        "R"
    }
}

impl Component for Inductor {
    fn reactance(&self, freq: f64) -> f64 {
        2.0 * PI * freq * self.0
    }
    fn symbol(&self) -> &'static str {
        "L"
    }
}

impl Component for Capacitor {
    fn reactance(&self, freq: f64) -> f64 {
        -1.0 / (2.0 * PI * freq * self.0)
    }
    fn symbol(&self) -> &'static str {
        "C"
    }
}

/// 串聯總電抗。
pub fn total_reactance(parts: &[Box<dyn Component>], freq: f64) -> f64 {
    parts.iter().map(|p| p.reactance(freq)).sum()
}

/// 切片中最大的值。
pub fn largest<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    let mut iter = xs.iter().copied();
    let mut best = iter.next()?;
    for x in iter {
        if x > best {
            best = x;
        }
    }
    Some(best)
}
