//! 第一個 Rust 程式：對照 C 的 printf 與 C++ 的 cout。
//!
//! cargo run -p ch00-hello --example hello

fn main() {
    println!("Hello, 資工系!");
    println!("Rust 的原始碼一律是 UTF-8，中文不會變亂碼。");

    // println! 是巨集：格式字串在編譯時就會檢查，參數數量不對會編譯失敗
    let year = 2026;
    println!("今年是 {year} 年，{} 加 {} 等於 {}", 1, 2, 1 + 2);
}
