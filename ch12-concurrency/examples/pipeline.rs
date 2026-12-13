//! 取樣 → 濾波 → 告警 三段管線：用 channel 串接執行緒，用 recv_timeout 處理逾時。
//!
//! cargo run -p ch12-concurrency --example pipeline

use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// 取樣執行緒：每 5 ms 送出一筆溫度，送完 n 筆後結束（傳送端被 drop，channel 隨之關閉）
fn sampler(n: u32) -> Receiver<f64> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut seed: u32 = 12345;
        for i in 0..n {
            // 簡單的偽隨機雜訊（不依賴外部套件）
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let noise = (seed >> 16) as f64 / 65536.0 - 0.5;
            let temp = 25.0 + if i > 20 { 0.8 * (i - 20) as f64 } else { 0.0 };
            if tx.send(temp + noise).is_err() {
                return; // 接收端已經不要了
            }
            thread::sleep(Duration::from_millis(5));
        }
    });
    rx
}

/// 濾波執行緒：4 點移動平均
fn moving_average(input: Receiver<f64>) -> Receiver<f64> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut window = VecDeque::new();
        for v in input {
            window.push_back(v);
            if window.len() > 4 {
                window.pop_front();
            }
            let avg = window.iter().sum::<f64>() / window.len() as f64;
            if tx.send(avg).is_err() {
                return;
            }
        }
    });
    rx
}

fn main() {
    const LIMIT: f64 = 35.0;
    let filtered = moving_average(sampler(40));

    let mut count = 0;
    loop {
        match filtered.recv_timeout(Duration::from_secs(2)) {
            Ok(v) => {
                count += 1;
                if v > LIMIT {
                    println!("⚠️ 第 {count} 筆濾波後溫度 {v:.1} °C 超過 {LIMIT} °C，切斷電源！");
                    break;
                }
                if count % 5 == 0 {
                    println!("第 {count:2} 筆：{v:.1} °C");
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                println!("逾時：感測器沒有回應");
                break;
            }
            Err(RecvTimeoutError::Disconnected) => {
                println!("取樣結束，共 {count} 筆，沒有觸發告警");
                break;
            }
        }
    }
}
