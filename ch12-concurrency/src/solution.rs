// 第 12 章參考解答

use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread;

/// 每個通道一個執行緒計算 RMS。
pub fn parallel_rms(channels: &[Vec<f64>]) -> Vec<f64> {
    thread::scope(|s| {
        let handles: Vec<_> = channels
            .iter()
            .map(|xs| {
                s.spawn(move || {
                    if xs.is_empty() {
                        0.0
                    } else {
                        (xs.iter().map(|x| x * x).sum::<f64>() / xs.len() as f64).sqrt()
                    }
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// 加總 channel 收到的所有數值。
pub fn sum_channel(rx: Receiver<f64>) -> f64 {
    rx.into_iter().sum()
}

/// 多個執行緒共同累加一個計數器。
pub fn count_parallel(threads: usize, per_thread: u64) -> u64 {
    let count = Arc::new(Mutex::new(0u64));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let count = Arc::clone(&count);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *count.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let total = *count.lock().unwrap();
    total
}
