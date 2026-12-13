// 第 11 章專題練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch11-project-rlc
#![allow(unused_variables)]

use crate::{Circuit, Complex, Point};
use std::ops::{Add, Div, Mul, Sub};

// ── 第一部分：複數運算（運算子多載）────────────────────────────

impl Add for Complex {
    type Output = Complex;
    /// (a + bj) + (c + dj) = (a + c) + (b + d)j
    fn add(self, rhs: Complex) -> Complex {
        todo!()
    }
}

impl Sub for Complex {
    type Output = Complex;
    /// (a + bj) − (c + dj) = (a − c) + (b − d)j
    fn sub(self, rhs: Complex) -> Complex {
        todo!()
    }
}

impl Mul for Complex {
    type Output = Complex;
    /// (a + bj)(c + dj) = (ac − bd) + (ad + bc)j
    fn mul(self, rhs: Complex) -> Complex {
        todo!()
    }
}

impl Div for Complex {
    type Output = Complex;
    /// (a + bj) / (c + dj) = [(ac + bd) + (bc − ad)j] / (c² + d²)
    fn div(self, rhs: Complex) -> Complex {
        todo!()
    }
}

impl Complex {
    /// 大小 |z| = √(re² + im²)。提示：`f64::hypot`。
    pub fn abs(self) -> f64 {
        todo!()
    }

    /// 相角（弧度）。提示：`self.im.atan2(self.re)`。
    pub fn arg(self) -> f64 {
        todo!()
    }
}

// ── 第二部分：電路計算 ──────────────────────────────────────────

impl Circuit {
    /// 建立電路。`r < 0`，或 `l`、`c` 小於等於 0 時回傳 `Err`。
    pub fn new(r: f64, l: f64, c: f64) -> Result<Circuit, String> {
        todo!()
    }

    /// 頻率 f 下的總阻抗 Z = R + j(ωL − 1/(ωC))，ω = 2πf。
    pub fn impedance(&self, f: f64) -> Complex {
        todo!()
    }

    /// 諧振頻率 f0 = 1 / (2π√(LC))。
    pub fn resonant_freq(&self) -> f64 {
        todo!()
    }

    /// 品質因數 Q = (1/R)·√(L/C)。
    pub fn q_factor(&self) -> f64 {
        todo!()
    }

    /// 電源振幅 v、頻率 f 時的複數電流 I = V / Z（V 是實數 v + 0j）。
    pub fn current(&self, v: f64, f: f64) -> Complex {
        todo!()
    }

    /// 在 `f_start` 到 `f_stop` 之間以「對數刻度」取 `n` 個點（n >= 2，包含兩端），
    /// 每點記錄頻率與電流大小。相鄰兩點的頻率比值相同，
    /// 例如 `sweep(v, 10.0, 1000.0, 3)` 的頻率是 10、100、1000。
    /// 提示：比值 = (f_stop / f_start)^(1/(n−1))，用 `powf`；第 k 點是 f_start × 比值^k。
    pub fn sweep(&self, v: f64, f_start: f64, f_stop: f64, n: usize) -> Vec<Point> {
        todo!()
    }
}
