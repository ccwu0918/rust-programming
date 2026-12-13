// 第 3 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch03-control-flow
#![allow(unused_variables)]

/// 依單顆鋰電池電壓 `v` 回傳狀態：
///
/// | 電壓 | 回傳 |
/// |---|---|
/// | v >= 4.0 | "滿電" |
/// | 3.7 <= v < 4.0 | "正常" |
/// | 3.4 <= v < 3.7 | "偏低" |
/// | v < 3.4 | "請充電" |
pub fn battery_level(v: f64) -> &'static str {
    todo!()
}

/// 把電阻色碼的顏色轉成數字：
/// 黑 0、棕 1、紅 2、橙 3、黃 4、綠 5、藍 6、紫 7、灰 8、白 9。
/// 認識的顏色回傳 `Some(數字)`，不認識的回傳 `None`。提示：用 `match`。
pub fn color_digit(color: &str) -> Option<u32> {
    todo!()
}

/// 判斷西元 `year` 是否為閏年：能被 4 整除但不能被 100 整除，或能被 400 整除。
pub fn is_leap_year(year: u32) -> bool {
    todo!()
}

/// RC 充電時，電容電壓至少要經過幾個「整數個」時間常數 τ，
/// 才會達到電源電壓的 `percent`%（0 < percent < 100）。
/// 經過 n 個 τ 後的比例為 1 − e^(−n)，例如：
///
/// - `time_constants_to(63.0) == 1`（1 − e^−1 ≈ 63.2%）
/// - `time_constants_to(99.0) == 5`（1 − e^−5 ≈ 99.3%）
///
/// 提示：用迴圈從 n = 1 開始試；`(-x).exp()` 計算 e^(−x)。
pub fn time_constants_to(percent: f64) -> u32 {
    todo!()
}
