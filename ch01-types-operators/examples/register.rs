//! 用 u8 模擬 8 個 LED 的 GPIO 輸出暫存器，練習位元運算。
//!
//! cargo run -p ch01-types-operators --example register

fn main() {
    let mut port_b: u8 = 0; // 要修改，所以要 mut

    // 逐一點亮 LED0 ~ LED7（OR 設定位元）
    for n in 0..8 {
        port_b |= 1 << n;
        println!("點亮 LED{n} → {port_b:08b}");
    }

    // 反轉偶數位元（XOR）
    port_b ^= 0b0101_0101;
    println!("反轉偶數位 → {port_b:08b}");

    // 清除高 4 位：x & !mask（C 寫成 x & ~mask）
    port_b &= !0xF0;
    println!("清除高 4 位 → {port_b:08b}");

    // 讀取 LED3 的狀態
    let on = port_b & (1 << 3) != 0;
    println!("LED3 亮著嗎？{on}");

    // 全部反相：C 用 ~，Rust 用 !
    println!("全部反相 → {:08b}", !port_b);
    println!("目前亮著 {} 顆 LED", port_b.count_ones());

    // 歐姆定律與型態轉換
    let milliamps: u32 = 25;
    let resistance = 470.0; // 推斷為 f64
    let amps = milliamps as f64 / 1000.0; // 整數要明確轉成 f64
    println!(
        "{milliamps} mA 流過 {resistance} Ω，功率 {:.3} W",
        amps.powi(2) * resistance
    );
    println!("峰值 155 V 的有效值 = {:.1} V", 155.0 / 2f64.sqrt());
}
