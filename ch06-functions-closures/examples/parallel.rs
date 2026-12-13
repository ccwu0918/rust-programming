//! 並聯電阻：用切片參數取代 C++ 的函式多載；函式也可以當參數傳遞。
//!
//! cargo run -p ch06-functions-closures --example parallel

fn parallel(rs: &[f64]) -> f64 {
    1.0 / rs.iter().map(|r| 1.0 / r).sum::<f64>()
}

fn series(rs: &[f64]) -> f64 {
    rs.iter().sum()
}

// Rust 沒有預設參數：用名字不同的函式表達「有沒有給導線電阻」
fn wire_loss(i: f64) -> f64 {
    wire_loss_with_r(i, 0.5)
}

fn wire_loss_with_r(i: f64, r: f64) -> f64 {
    i * i * r
}

/// 函式指標當參數：fn(&[f64]) -> f64
fn show(name: &str, f: fn(&[f64]) -> f64) {
    println!("{name}(220, 470) = {:.1} Ω", f(&[220.0, 470.0]));
}

fn main() {
    println!("100Ω // 100Ω = {} Ω", parallel(&[100.0, 100.0]));
    println!("1k // 2k // 2k = {} Ω", parallel(&[1e3, 2e3, 2e3]));

    let bank = vec![330.0; 4]; // 四顆 330Ω
    println!("四顆 330Ω 並聯 = {:.1} Ω", parallel(&bank)); // Vec 借用成切片

    show("series", series);
    show("parallel", parallel);

    println!("10 A 流過預設 0.5 Ω 導線，損耗 {:.1} W", wire_loss(10.0));
    println!(
        "10 A 流過 0.1 Ω 導線，損耗 {:.1} W",
        wire_loss_with_r(10.0, 0.1)
    );
}
