// 第 2 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch02-input-output
#![allow(unused_variables)]

/// 回傳「名稱: 數值 單位」，數值固定兩位小數。
/// 例如 `format_reading("電壓", 3.3, "V") == "電壓: 3.30 V"`。
pub fn format_reading(name: &str, value: f64, unit: &str) -> String {
    todo!()
}

/// 從一行文字解析出電壓與電阻，例如 `"12 470"` → `Ok((12.0, 470.0))`。
///
/// 下列情況回傳 `Err`（錯誤訊息內容自訂）：
/// - 不是剛好兩個以空白分隔的欄位（例如 `"12"`、`"1 2 3"`）
/// - 任一欄位不是數字（例如 `"abc 1"`）
/// - 電阻小於或等於 0
///
/// 提示：`split_whitespace`、`collect::<Vec<&str>>()`、`parse::<f64>()`、`map_err`。
pub fn parse_vr(line: &str) -> Result<(f64, f64), String> {
    todo!()
}
