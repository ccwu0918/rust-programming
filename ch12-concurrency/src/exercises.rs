// 第 12 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch12-concurrency
#![allow(unused_variables)]

use std::sync::mpsc::Receiver;

/// 為每個通道各開一個執行緒計算有效值 RMS = √(平方和 / 點數)，
/// 並依原本的通道順序回傳結果。空的通道 RMS 為 0。
///
/// 提示：`std::thread::scope(|s| { ... })` 裡用 `s.spawn(...)` 開執行緒，
/// 可以直接借用 `channels`；把每個 handle 收集起來，再依序 `join()`。
pub fn parallel_rms(channels: &[Vec<f64>]) -> Vec<f64> {
    todo!()
}

/// 從 `rx` 持續接收數值，直到所有傳送端都關閉，回傳總和。
/// 提示：`for v in rx { ... }`。
pub fn sum_channel(rx: Receiver<f64>) -> f64 {
    todo!()
}

/// 開 `threads` 個執行緒，每個執行緒把同一個共享計數器加 1、共加 `per_thread` 次，
/// 全部結束後回傳計數器的值（應該等於 threads × per_thread）。
/// 提示：`Arc<Mutex<u64>>` 或 `AtomicU64`。
pub fn count_parallel(threads: usize, per_thread: u64) -> u64 {
    todo!()
}
