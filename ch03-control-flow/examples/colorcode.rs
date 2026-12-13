//! 四環電阻色碼：match 可以直接比對字串，而且不會穿透。
//!
//! cargo run -p ch03-control-flow --example colorcode

fn digit(color: &str) -> Option<u32> {
    let d = match color {
        "黑" => 0,
        "棕" => 1,
        "紅" => 2,
        "橙" => 3,
        "黃" => 4,
        "綠" => 5,
        "藍" => 6,
        "紫" => 7,
        "灰" => 8,
        "白" => 9,
        _ => return None, // 不認識的顏色：沒有值
    };
    Some(d)
}

fn main() {
    let bands = [
        ["黃", "紫", "棕"], // 47 × 10¹ = 470 Ω
        ["棕", "黑", "紅"], // 10 × 10² = 1 kΩ
        ["紅", "紅", "橙"], // 22 × 10³ = 22 kΩ
        ["粉", "黑", "黑"], // 錯誤的顏色
    ];
    for b in bands {
        // 三個都是 Some 才計算；任何一個是 None 就走 else
        if let (Some(d1), Some(d2), Some(m)) = (digit(b[0]), digit(b[1]), digit(b[2])) {
            let ohm = (d1 * 10 + d2) as u64 * 10u64.pow(m);
            println!("{b:?} → {ohm} Ω");
        } else {
            println!("{b:?} → 無法辨識的色環");
        }
    }
}
