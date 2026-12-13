//! 鋰電池電量指示：if 是運算式、match 可以加條件。
//!
//! cargo run -p ch03-control-flow --example battery

fn main() {
    for v in [4.15, 3.85, 3.55, 3.2] {
        // if 是運算式：直接把結果指定給變數（取代 C 的 ?: 三元運算子）
        let level = if v >= 4.0 {
            "滿電 ●●●●"
        } else if v >= 3.7 {
            "正常 ●●●○"
        } else if v >= 3.4 {
            "偏低 ●●○○"
        } else {
            "請充電 ●○○○"
        };

        // match 加上 guard（if 條件）
        let led = match v {
            x if x >= 4.0 => "綠燈",
            x if x >= 3.4 => "黃燈",
            _ => "紅燈閃爍",
        };

        println!("{v:.2} V → {level:<10} {led}");
    }
}
