//! 解析 BOM 表（Bill of Materials）的元件標記：字串處理與 BTreeMap。
//!
//! cargo run -p ch05-collections --example bom

use std::collections::BTreeMap;

fn main() {
    let bom = "R1, R2, C1, U1, R3, C2, D1, LED1, R4, U2, J1";

    // BTreeMap 會依鍵排序（HashMap 的順序不固定）
    let mut count: BTreeMap<&str, u32> = BTreeMap::new();
    for reference in bom.split(',') {
        let reference = reference.trim();
        // 去掉尾端數字，剩下的就是元件類別，例如 "LED1" → "LED"
        let kind = reference.trim_end_matches(|c: char| c.is_ascii_digit());
        *count.entry(kind).or_insert(0) += 1;
    }

    let names: BTreeMap<&str, &str> = [
        ("C", "電容"),
        ("D", "二極體"),
        ("J", "連接器"),
        ("LED", "發光二極體"),
        ("R", "電阻"),
        ("U", "IC"),
    ]
    .into_iter()
    .collect();

    for (kind, n) in &count {
        let name = names.get(kind).unwrap_or(&"未知");
        println!("{kind:<4} {name:<6} × {n}");
    }

    // UTF-8：len 是位元組數，chars 是字元
    let label = "R1=4.7kΩ";
    println!(
        "\n{label:?} 有 {} 個位元組、{} 個字元",
        label.len(),
        label.chars().count()
    );
    for (i, c) in label.char_indices() {
        print!("[{i}]{c} ");
    }
    println!();
}
