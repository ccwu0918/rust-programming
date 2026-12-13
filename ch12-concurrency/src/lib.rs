//! 第 12 章（進階）：無懼並行 — 執行緒、channel 與 Arc&lt;Mutex&gt;
//!
//! 練習題在 `src/exercises.rs`，完成後執行 `cargo test -p ch12-concurrency`。

#[cfg(not(feature = "solution"))]
mod exercises;
#[cfg(not(feature = "solution"))]
#[allow(unused_imports)] // 有些章節的練習只有 impl，沒有可匯出的項目
pub use exercises::*;

#[cfg(feature = "solution")]
mod solution;
#[cfg(feature = "solution")]
#[allow(unused_imports)]
pub use solution::*;
