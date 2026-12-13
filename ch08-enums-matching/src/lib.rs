//! 第 8 章：enum 與模式比對 — 沒有 null 的世界
//!
//! 練習題在 `src/exercises.rs`，完成後執行 `cargo test -p ch08-enums-matching`。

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
