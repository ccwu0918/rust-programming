// 第 2 章參考解答

/// 回傳「名稱: 數值 單位」，數值固定兩位小數。
pub fn format_reading(name: &str, value: f64, unit: &str) -> String {
    format!("{name}: {value:.2} {unit}")
}

/// 從一行文字解析出電壓與電阻。
pub fn parse_vr(line: &str) -> Result<(f64, f64), String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 2 {
        return Err(format!("需要兩個數字，實際有 {} 個欄位", parts.len()));
    }
    let v: f64 = parts[0].parse().map_err(|e| format!("電壓格式錯誤：{e}"))?;
    let r: f64 = parts[1].parse().map_err(|e| format!("電阻格式錯誤：{e}"))?;
    if r <= 0.0 {
        return Err("電阻必須大於 0".to_string());
    }
    Ok((v, r))
}
