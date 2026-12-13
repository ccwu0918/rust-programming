// 第 5 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch05-collections
#![allow(unused_variables)]

use std::collections::HashMap;

/// 回傳取樣值的 (平均, 峰對峰值, 有效值)。
/// 峰對峰值 = 最大值 − 最小值；有效值 RMS = √(平方的平均)。
/// `samples` 是空的時候回傳 `(0.0, 0.0, 0.0)`。
pub fn stats(samples: &[f64]) -> (f64, f64, f64) {
    todo!()
}

/// 回傳 24 小時用電量中最大值所在的時段（0~23）。
/// 若有多個時段同為最大，回傳最早的那一個。
pub fn peak_hour(kwh: &[f64; 24]) -> usize {
    todo!()
}

/// 統計 BOM 字串中各類元件的數量。
/// 元件之間以逗號分隔，可能有多餘的空白；類別是標記去掉尾端數字後的部分。
/// 例如 `"R1, R2,C1 , LED1"` → `{"R": 2, "C": 1, "LED": 1}`。
/// 空字串回傳空的 HashMap。
/// 提示：`split(',')`、`trim()`、`trim_end_matches(|c: char| c.is_ascii_digit())`、
/// `entry(...).or_insert(0)`。
pub fn count_parts(bom: &str) -> HashMap<String, usize> {
    todo!()
}
