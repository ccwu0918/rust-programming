//! 整數溢位的處理：C 的未定義行為，在 Rust 有四種明確的選擇。
//!
//! cargo run -p ch01-types-operators --example overflow

fn main() {
    let level: u8 = 250;

    // 1. wrapping：繞回（跟 C 的無號整數一樣）
    println!("wrapping_add(10)   = {}", level.wrapping_add(10));

    // 2. checked：回傳 Option，溢位時是 None
    println!("checked_add(10)    = {:?}", level.checked_add(10));
    println!("checked_add(3)     = {:?}", level.checked_add(3));

    // 3. saturating：停在最大值（PWM 佔空比、音量很常用）
    println!("saturating_add(10) = {}", level.saturating_add(10));

    // 4. overflowing：回傳結果與「有沒有溢位」
    println!("overflowing_add(10)= {:?}", level.overflowing_add(10));

    // as 轉型會截斷，try_from 會檢查
    let big: i32 = 300;
    println!("300 as u8          = {}", big as u8);
    println!("u8::try_from(300)  = {:?}", u8::try_from(big));

    // 直接寫 level + 10 會怎樣？
    // Debug 模式（cargo run）會 panic：attempt to add with overflow
    // 把下面這行的註解拿掉試試看（編譯器看得出是常數時，甚至會直接編譯錯誤）
    // let x = std::hint::black_box(level) + 10;
}
