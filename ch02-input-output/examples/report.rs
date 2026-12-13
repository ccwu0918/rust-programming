//! 印出一張對齊的量測報表，練習 println! 的寬度、精度與 {:?}。
//!
//! cargo run -p ch02-input-output --example report

fn main() {
    let names = ["VCC", "VREF", "ADC0", "ADC1"];
    let volts = [5.02, 2.499, 1.8731, 0.0042];

    // 寬度以字元數計算，中文在終端機佔兩格會對不齊，所以表頭用英文
    println!("{:<6}|{:>10}|{:>12}", "Node", "Volt(V)", "Sci");
    println!("------+----------+------------");
    for (name, v) in names.iter().zip(volts.iter()) {
        println!("{name:<6}|{v:>10.3}|{v:>12.3e}");
    }

    // {:?} 可以直接印陣列；{:#?} 會換行排版
    println!("\n全部電壓：{volts:?}");

    // 進位轉換
    let reg = 0xA5u8;
    println!("暫存器 = {reg} = {reg:#X} = {reg:#010b}");

    // format! 回傳 String，不用擔心緩衝區溢位
    let label = format!("{}={:.2}V", names[0], volts[0]);
    println!("標籤：{label:?}，長度 {} 位元組", label.len());

    eprintln!("（這一行印到標準錯誤）");
}
