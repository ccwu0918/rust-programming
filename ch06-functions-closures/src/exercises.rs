// 第 6 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch06-functions-closures
#![allow(unused_variables)]

/// 回傳分壓電路的輸出電壓 Vout = Vin · R2 / (R1 + R2)。
/// R1 或 R2 小於 0，或 R1 + R2 等於 0 時回傳 `Err`（訊息自訂）。
pub fn divider(vin: f64, r1: f64, r2: f64) -> Result<f64, String> {
    todo!()
}

/// 回傳多個電阻並聯的等效電阻。
/// 切片是空的，或任一電阻小於等於 0 時回傳 `Err`。
/// 例如 `parallel(&[100.0, 100.0]) == Ok(50.0)`。
pub fn parallel(rs: &[f64]) -> Result<f64, String> {
    todo!()
}

/// 回傳一個閉包 f，使得 `f(raw) == raw * gain + offset`。
/// 提示：`move |raw| ...`。
pub fn make_calibrator(gain: f64, offset: f64) -> impl Fn(f64) -> f64 {
    // 閉包的內容還沒寫，呼叫時會 panic；請把 todo!() 換成正確的公式
    move |raw: f64| -> f64 { todo!() }
}

/// 把字串解析成 f64，乘上 `scale` 後回傳。解析失敗時把錯誤原樣往上回傳。
/// 例如 `parse_and_scale(" 3.3 ", 2.0) == Ok(6.6)`。
/// 提示：`s.trim().parse::<f64>()?`，函式只需要兩行。
pub fn parse_and_scale(s: &str, scale: f64) -> Result<f64, std::num::ParseFloatError> {
    todo!()
}
