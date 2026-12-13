//! 4 個 ADC 通道同時取樣並計算 RMS：thread::scope 可以直接借用區域變數。
//!
//! cargo run -p ch12-concurrency --example adc

use std::f64::consts::{PI, SQRT_2};
use std::thread;
use std::time::{Duration, Instant};

/// 模擬一個通道取樣 n 點（每點睡一下，模擬硬體轉換時間）
fn sample(ch: usize, n: usize) -> Vec<f64> {
    let freq = (ch + 1) as f64;
    let amp = 1.0 + 0.5 * ch as f64;
    (0..n)
        .map(|i| {
            thread::sleep(Duration::from_micros(50));
            amp * (2.0 * PI * freq * i as f64 / n as f64).sin()
        })
        .collect()
}

fn rms(xs: &[f64]) -> f64 {
    (xs.iter().map(|x| x * x).sum::<f64>() / xs.len() as f64).sqrt()
}

fn main() {
    const CHANNELS: usize = 4;
    const POINTS: usize = 400;

    let start = Instant::now();
    let serial: Vec<f64> = (0..CHANNELS).map(|ch| rms(&sample(ch, POINTS))).collect();
    let t_serial = start.elapsed();

    // 每個通道一個執行緒；scope 結束前保證全部執行緒都結束
    let start = Instant::now();
    let parallel: Vec<f64> = thread::scope(|s| {
        let handles: Vec<_> = (0..CHANNELS)
            .map(|ch| s.spawn(move || rms(&sample(ch, POINTS))))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("執行緒不應該 panic"))
            .collect()
    });
    let t_parallel = start.elapsed();

    for (ch, v) in parallel.iter().enumerate() {
        println!(
            "通道 {ch}：RMS = {v:.3}（理論值 {:.3}）",
            (1.0 + 0.5 * ch as f64) / SQRT_2
        );
    }
    assert_eq!(serial, parallel);
    println!("依序取樣 {t_serial:.0?}，同時取樣 {t_parallel:.0?}");
}
