//! 可能失效的感測器讀值：Option 取代空指標。
//!
//! cargo run -p ch08-enums-matching --example sensors

/// 模擬讀取感測器：某些通道會沒有回應
fn read_channel(ch: usize) -> Option<f64> {
    match ch {
        0 => Some(3.28),
        1 => None, // 沒有回應
        2 => Some(-0.4),
        3 => Some(5.6),
        _ => None,
    }
}

fn classify(reading: Option<f64>) -> &'static str {
    match reading {
        None => "感測器沒有回應",
        Some(v) if v < 0.0 => "數值異常",
        Some(v) if v <= 3.3 => "正常範圍",
        Some(_) => "超出量程",
    }
}

/// 回傳 Option 的函式裡可以用 ?：任何一個是 None，整個就是 None
fn differential(a: usize, b: usize) -> Option<f64> {
    let va = read_channel(a)?;
    let vb = read_channel(b)?;
    Some(va - vb)
}

fn main() {
    for ch in 0..5 {
        let r = read_channel(ch);
        println!("通道 {ch}：{r:?} → {}", classify(r));
    }

    // if let：只關心有值的情況
    if let Some(v) = read_channel(0) {
        println!("\n通道 0 的讀值是 {v} V");
    }

    // let-else：沒值就提早離開
    let Some(v3) = read_channel(3) else {
        println!("通道 3 沒有回應");
        return;
    };
    println!("通道 3 的讀值是 {v3} V");

    // 常用的 Option 方法
    println!("通道 1 沒值時用 0：{}", read_channel(1).unwrap_or(0.0));
    println!(
        "通道 0 換算成 mV：{:?}",
        read_channel(0).map(|v| v * 1000.0)
    );
    println!("差動 0−3：{:?}", differential(0, 3));
    println!("差動 0−1：{:?}", differential(0, 1));

    // 把所有有值的讀數收集起來
    let valid: Vec<f64> = (0..5).filter_map(read_channel).collect();
    println!("有效讀值：{valid:?}");
}
