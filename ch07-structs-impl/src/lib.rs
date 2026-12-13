//! 第 7 章：struct 與 impl — Rust 的「類別」
//!
//! 練習題在 `src/exercises.rs`，完成後執行 `cargo test -p ch07-structs-impl`。

pub mod motor;

mod types;
pub use types::*;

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
