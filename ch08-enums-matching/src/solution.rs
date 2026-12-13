// 第 8 章參考解答

use crate::Command;

/// 把文字指令解析成 Command。
pub fn parse_command(line: &str) -> Option<Command> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() {
        ["start"] => Some(Command::Start),
        ["stop"] => Some(Command::Stop),
        ["status"] => Some(Command::Status),
        ["set", n] => n.parse().ok().map(Command::SetRpm),
        _ => None,
    }
}

/// 指令的中文描述。
pub fn describe(cmd: Command) -> String {
    match cmd {
        Command::Start => "啟動".to_string(),
        Command::Stop => "停止".to_string(),
        Command::SetRpm(r) => format!("設定轉速 {r}"),
        Command::Status => "查詢狀態".to_string(),
    }
}

/// 有效讀值的平均。
pub fn average_valid(readings: &[Option<f64>]) -> Option<f64> {
    let valid: Vec<f64> = readings.iter().flatten().copied().collect();
    if valid.is_empty() {
        None
    } else {
        Some(valid.iter().sum::<f64>() / valid.len() as f64)
    }
}
