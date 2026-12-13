// 第 10 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch10-errors-files
#![allow(unused_variables)]

use crate::{LogError, Record};
use std::io::{self, BufRead, Write};

/// 把紀錄以 CSV 格式寫到 `w`。第一行是表頭 `second,volt,amp`，之後每筆一行；
/// 秒數是整數，電壓與電流固定 3 位小數。例如：
///
/// ```text
/// second,volt,amp
/// 0,12.000,1.500
/// 1,11.950,1.520
/// ```
///
/// 提示：`writeln!(w, "...", ...)?`。
pub fn write_log<W: Write>(w: &mut W, recs: &[Record]) -> io::Result<()> {
    todo!()
}

/// 從 `r` 讀取 `write_log` 產生的 CSV（第一行是表頭，要跳過）。
///
/// - 讀取失敗：`Err(LogError::Io(..))`（用 `?` 就會自動轉換）
/// - 欄位數不是 3，或數字解析失敗：`Err(LogError::Format { line, .. })`
/// - 電壓 < 0 或 > `MAX_VOLT`：`Err(LogError::Range { line, volt })`
/// - 只有表頭沒有資料：`Ok(空的 Vec)`
///
/// `line` 是該筆資料在檔案中的行號：表頭是第 1 行，第一筆資料是第 2 行。
/// 提示：`r.lines().enumerate()`、`split(',')`、`parse::<f64>()`、`map_err`。
pub fn read_log<R: BufRead>(r: R) -> Result<Vec<Record>, LogError> {
    todo!()
}
