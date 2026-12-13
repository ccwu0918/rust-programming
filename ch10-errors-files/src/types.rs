// 第 10 章練習用的型態定義，不要修改。

use std::fmt;
use std::io;

/// 一筆量測紀錄。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Record {
    /// 第幾秒
    pub second: u32,
    /// 電壓 V
    pub volt: f64,
    /// 電流 A
    pub amp: f64,
}

/// 電壓量程上限：小於 0 或大於 MAX_VOLT 都算超出量程。
pub const MAX_VOLT: f64 = 30.0;

/// 讀取記錄檔可能發生的錯誤。
#[derive(Debug)]
pub enum LogError {
    /// 讀取失敗
    Io(io::Error),
    /// 第 `line` 行格式錯誤（表頭是第 1 行，第一筆資料是第 2 行）
    Format { line: usize, msg: String },
    /// 第 `line` 行電壓超出量程
    Range { line: usize, volt: f64 },
}

impl fmt::Display for LogError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LogError::Io(e) => write!(f, "讀取失敗：{e}"),
            LogError::Format { line, msg } => write!(f, "第 {line} 行格式錯誤：{msg}"),
            LogError::Range { line, volt } => {
                write!(f, "第 {line} 行電壓 {volt} V 超出量程 0~{MAX_VOLT} V")
            }
        }
    }
}

impl std::error::Error for LogError {}

/// 讓 io::Error 可以用 ? 自動轉成 LogError::Io。
impl From<io::Error> for LogError {
    fn from(e: io::Error) -> Self {
        LogError::Io(e)
    }
}
