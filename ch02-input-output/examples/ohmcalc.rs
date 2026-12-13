//! 歐姆定律計算機：從標準輸入讀電壓與電阻，示範 read_line、parse 與 Result。
//!
//! echo "12 470" | cargo run -p ch02-input-output --example ohmcalc

use std::io::{self, Write};
use std::process;

fn main() {
    print!("請輸入電壓(V) 與電阻(Ω)，以空白分隔：");
    io::stdout().flush().expect("無法輸出"); // print! 不換行，要手動 flush 才會立刻顯示

    let mut line = String::new();
    if let Err(e) = io::stdin().read_line(&mut line) {
        eprintln!("讀取失敗：{e}");
        process::exit(1);
    }

    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 2 {
        eprintln!("\n需要兩個數字，實際讀到 {} 個", parts.len());
        process::exit(1);
    }

    // match 同時處理成功與失敗
    let v: f64 = match parts[0].parse() {
        Ok(x) => x,
        Err(e) => {
            eprintln!("\n電壓格式錯誤：{e}");
            process::exit(1);
        }
    };
    let r: f64 = match parts[1].parse() {
        Ok(x) if x > 0.0 => x, // match 可以加條件（guard）
        Ok(_) => {
            eprintln!("\n電阻必須大於 0");
            process::exit(1);
        }
        Err(e) => {
            eprintln!("\n電阻格式錯誤：{e}");
            process::exit(1);
        }
    };

    let i = v / r;
    println!("\nI = {i:.4} A = {:.2} mA", i * 1000.0);
    println!("P = {:.4} W", v * i);
}
