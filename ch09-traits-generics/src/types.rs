// 第 9 章練習用的型態定義，不要修改。

/// 交流電路中的被動元件。
pub trait Component {
    /// 回傳在頻率 `freq`（Hz）下的電抗（Ω）：電感為正，電容為負，電阻為 0。
    fn reactance(&self, freq: f64) -> f64;

    /// 元件的代號，例如 "R"、"L"、"C"。
    fn symbol(&self) -> &'static str;

    /// 預設實作：回傳「代號 + 在該頻率下的電抗」，例如 "L: 62.83 Ω"。不需要修改。
    fn describe(&self, freq: f64) -> String {
        format!("{}: {:.2} Ω", self.symbol(), self.reactance(freq))
    }
}

/// 電阻，單位 Ω。
pub struct Resistor(pub f64);

/// 電感，單位 H。
pub struct Inductor(pub f64);

/// 電容，單位 F。
pub struct Capacitor(pub f64);
