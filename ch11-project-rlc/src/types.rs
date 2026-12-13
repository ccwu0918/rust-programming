// 第 11 章練習用的型態定義，不要修改。

/// 複數 re + im·j。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    /// 建立複數。
    pub const fn new(re: f64, im: f64) -> Self {
        Complex { re, im }
    }
}

/// 串聯 RLC 電路。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circuit {
    /// 電阻 Ω
    pub r: f64,
    /// 電感 H
    pub l: f64,
    /// 電容 F
    pub c: f64,
}

/// 頻率掃描的一個點。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// 頻率 Hz
    pub freq: f64,
    /// 電流大小 |I|（A）
    pub i_mag: f64,
}
