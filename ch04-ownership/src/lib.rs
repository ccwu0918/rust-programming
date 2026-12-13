//! 第 4 章：所有權與借用 — Rust 的核心
//!
//! 練習題在 `src/exercises.rs`，完成後執行 `cargo test -p ch04-ownership`。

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
