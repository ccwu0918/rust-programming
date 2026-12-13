// 第 5 章參考解答

use std::collections::HashMap;

/// 回傳 (平均, 峰對峰值, 有效值)。
pub fn stats(samples: &[f64]) -> (f64, f64, f64) {
    if samples.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let n = samples.len() as f64;
    let avg = samples.iter().sum::<f64>() / n;
    let hi = samples.iter().cloned().fold(f64::MIN, f64::max);
    let lo = samples.iter().cloned().fold(f64::MAX, f64::min);
    let rms = (samples.iter().map(|v| v * v).sum::<f64>() / n).sqrt();
    (avg, hi - lo, rms)
}

/// 回傳用電最多的時段（同為最大時取最早）。
pub fn peak_hour(kwh: &[f64; 24]) -> usize {
    let mut peak = 0;
    for (h, &e) in kwh.iter().enumerate() {
        if e > kwh[peak] {
            peak = h;
        }
    }
    peak
}

/// 統計 BOM 字串中各類元件的數量。
pub fn count_parts(bom: &str) -> HashMap<String, usize> {
    let mut count = HashMap::new();
    for reference in bom.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let kind = reference.trim_end_matches(|c: char| c.is_ascii_digit());
        *count.entry(kind.to_string()).or_insert(0) += 1;
    }
    count
}
