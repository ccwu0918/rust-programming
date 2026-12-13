//! 多執行緒計數器：Arc<Mutex<T>> 與原子型態。
//!
//! cargo run -p ch12-concurrency --example counter

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    const THREADS: usize = 8;
    const PER_THREAD: u64 = 10_000;

    // 1. Arc<Mutex<T>>：資料包在鎖裡面，不上鎖拿不到
    let log = Arc::new(Mutex::new(Vec::new()));
    let count = Arc::new(Mutex::new(0u64));
    let mut handles = Vec::new();
    for id in 0..THREADS {
        let count = Arc::clone(&count);
        let log = Arc::clone(&log);
        handles.push(thread::spawn(move || {
            for _ in 0..PER_THREAD {
                *count.lock().unwrap() += 1; // 守衛在這一行結束時自動解鎖
            }
            log.lock().unwrap().push(format!("執行緒 {id} 完成"));
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "Mutex 計數 = {}（應該是 {}）",
        *count.lock().unwrap(),
        THREADS as u64 * PER_THREAD
    );
    println!("完成順序：{:?}", log.lock().unwrap());

    // 2. 單純的計數用原子型態更快，不需要鎖
    let atomic = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for _ in 0..PER_THREAD {
                    atomic.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("Atomic 計數 = {}", atomic.load(Ordering::Relaxed));

    // 在 C 裡，不加鎖直接 count++ 可以編譯但結果錯誤；
    // 在 Rust 裡，下面這段根本無法編譯（多個執行緒同時可變借用）：
    // let mut plain = 0;
    // thread::scope(|s| for _ in 0..THREADS { s.spawn(|| plain += 1); });
}
