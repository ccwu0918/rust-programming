// 第 6 章參考解答

/// 分壓電路輸出電壓。
pub fn divider(vin: f64, r1: f64, r2: f64) -> Result<f64, String> {
    if r1 < 0.0 || r2 < 0.0 {
        return Err("電阻不能是負的".to_string());
    }
    if r1 + r2 == 0.0 {
        return Err("電阻總和不能是 0".to_string());
    }
    Ok(vin * r2 / (r1 + r2))
}

/// 多個電阻並聯的等效電阻。
pub fn parallel(rs: &[f64]) -> Result<f64, String> {
    if rs.is_empty() {
        return Err("至少要一個電阻".to_string());
    }
    if rs.iter().any(|&r| r <= 0.0) {
        return Err("電阻必須大於 0".to_string());
    }
    Ok(1.0 / rs.iter().map(|r| 1.0 / r).sum::<f64>())
}

/// 回傳校正用的閉包。
pub fn make_calibrator(gain: f64, offset: f64) -> impl Fn(f64) -> f64 {
    move |raw| raw * gain + offset
}

/// 解析後乘上 scale，錯誤用 ? 往上回傳。
pub fn parse_and_scale(s: &str, scale: f64) -> Result<f64, std::num::ParseFloatError> {
    let v: f64 = s.trim().parse()?;
    Ok(v * scale)
}
