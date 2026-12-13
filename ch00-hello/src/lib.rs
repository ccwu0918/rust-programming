//! 第 0 章：從 C／C++ 到 Rust — Cargo 與第一個程式
//!
//! 練習題在 `src/exercises.rs`，完成後執行 `cargo test -p ch00-hello`。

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
