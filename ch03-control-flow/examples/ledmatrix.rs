//! 8×8 LED 點矩陣：巢狀迴圈、反向範圍與標籤 break。
//!
//! cargo run -p ch03-control-flow --example ledmatrix

fn main() {
    let heart: [u8; 8] = [
        0b0000_0000,
        0b0110_0110,
        0b1111_1111,
        0b1111_1111,
        0b0111_1110,
        0b0011_1100,
        0b0001_1000,
        0b0000_0000,
    ];

    for row in heart {
        for col in (0..8).rev() {
            let dot = if row & (1 << col) != 0 { "● " } else { "· " };
            print!("{dot}");
        }
        println!();
    }

    // 找出第一顆亮的 LED，用標籤一次跳出兩層迴圈
    println!();
    'scan: for (r, row) in heart.iter().enumerate() {
        for col in (0..8).rev() {
            if row & (1 << col) != 0 {
                println!("第一顆亮的 LED 在第 {r} 列、第 {} 行", 7 - col);
                break 'scan;
            }
        }
    }
}
