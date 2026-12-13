// 第 8 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch08-enums-matching
#![allow(unused_variables)]

use crate::Command;

/// 把一行文字指令解析成 `Command`。前後空白要忽略，指令一律小寫：
///
/// | 輸入 | 結果 |
/// |---|---|
/// | `"start"` | `Some(Command::Start)` |
/// | `"stop"` | `Some(Command::Stop)` |
/// | `"status"` | `Some(Command::Status)` |
/// | `"set 1500"` | `Some(Command::SetRpm(1500))` |
/// | 其他（例如 `"set"`、`"set abc"`、`"set 1 2"`、`"fly"`、`""`） | `None` |
///
/// 提示：`split_whitespace()` 後收集成 `Vec<&str>`，再用 `match parts.as_slice()` 比對
/// `["start"]`、`["set", n]` 這樣的切片模式；`n.parse().ok()` 把 Result 轉成 Option。
pub fn parse_command(line: &str) -> Option<Command> {
    todo!()
}

/// 用 match 回傳指令的中文描述：
/// Start → "啟動"、Stop → "停止"、SetRpm(r) → "設定轉速 r"（例如 "設定轉速 1500"）、Status → "查詢狀態"。
pub fn describe(cmd: Command) -> String {
    todo!()
}

/// 計算讀值中所有 `Some` 的平均；一個有效值都沒有時回傳 `None`。
/// 例如 `average_valid(&[Some(1.0), None, Some(3.0)]) == Some(2.0)`。
/// 提示：`iter().flatten()` 會跳過 None、取出 Some 裡面的值。
pub fn average_valid(readings: &[Option<f64>]) -> Option<f64> {
    todo!()
}
