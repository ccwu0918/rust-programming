//! 感測器校正：閉包捕捉參數；Drop 保證離開作用域時一定收尾。
//!
//! cargo run -p ch06-functions-closures --example calibrate

/// 回傳一個「已經設定好增益與偏移」的校正函式
fn make_calibrator(gain: f64, offset: f64) -> impl Fn(f64) -> f64 {
    move |raw| raw * gain + offset
}

/// 離開作用域時自動「關電源」（相當於 C++ 的解構子、Go 的 defer）
struct PowerGuard(&'static str);

impl Drop for PowerGuard {
    fn drop(&mut self) {
        println!("■ 關閉 {} 電源", self.0);
    }
}

/// 接收任何「f64 → f64」的函式或閉包
fn measure(name: &'static str, cal: impl Fn(f64) -> f64, raws: &[f64]) {
    println!("▶ 開啟 {name} 電源");
    let _guard = PowerGuard(name); // 函式結束時（含提早 return）自動 drop

    for &raw in raws {
        if raw < 0.0 {
            println!("  讀到負值，提早結束");
            return;
        }
        println!("  原始 {raw:.3} → 校正後 {:.3}", cal(raw));
    }
}

fn main() {
    let ch1 = make_calibrator(1.02, -0.05);
    let ch2 = make_calibrator(0.98, 0.10);
    measure("通道 1", ch1, &[1.0, 2.5, 3.3]);
    measure("通道 2", ch2, &[0.5, -1.0, 4.0]);

    // FnMut：會修改捕捉變數的閉包
    let mut count = 0;
    let mut next = || {
        count += 1;
        count
    };
    next();
    next();
    println!("第 {} 次取樣", next());

    // 閉包搭配迭代器
    let threshold = 3.0;
    let readings = [2.9, 3.1, 3.4, 2.7];
    let alarms: Vec<_> = readings.iter().filter(|&&v| v > threshold).collect();
    println!("超過 {threshold} V 的讀值：{alarms:?}");
}
