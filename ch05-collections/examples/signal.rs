//! 取樣訊號分析：Vec 與迭代器。
//!
//! cargo run -p ch05-collections --example signal

use std::f64::consts::PI;

fn main() {
    const AMP: f64 = 2.5;
    const OFFSET: f64 = 1.65;
    const N: usize = 64;

    // 用迭代器產生取樣點，collect 成 Vec
    let samples: Vec<f64> = (0..N)
        .map(|i| OFFSET + AMP * (2.0 * PI * i as f64 / N as f64).sin())
        .collect();
    println!("取樣點數 {}，容量 {}", samples.len(), samples.capacity());

    let n = samples.len() as f64;
    let avg = samples.iter().sum::<f64>() / n;
    let hi = samples.iter().cloned().fold(f64::MIN, f64::max);
    let lo = samples.iter().cloned().fold(f64::MAX, f64::min);
    let rms = (samples.iter().map(|v| v * v).sum::<f64>() / n).sqrt();

    println!("平均（直流分量）= {avg:.3} V");
    println!("峰對峰值 Vpp     = {:.3} V", hi - lo);
    println!("有效值 RMS       = {rms:.3} V");

    // 篩選：超過 3 V 的點有幾個
    let over = samples.iter().filter(|&&v| v > 3.0).count();
    println!("超過 3 V 的點：{over} 個");

    // 用 push 一點一點加入
    let mut peaks = Vec::new();
    for (i, w) in samples.windows(3).enumerate() {
        if w[1] > w[0] && w[1] >= w[2] {
            peaks.push(i + 1);
        }
    }
    println!("峰值出現在第 {peaks:?} 點");
}
