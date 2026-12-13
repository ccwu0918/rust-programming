//! 從 crate 外部使用 motor 模組：只看得到 pub 的方法。
//!
//! cargo run -p ch07-structs-impl --example motorctl

use ch07_structs_impl::motor::Motor;

fn main() {
    let mut spindle = Motor::new("主軸", 3000);
    let mut fan = Motor::new("散熱風扇", 1200);
    println!("建立了 {} 台馬達", Motor::count());

    // 還沒啟動就設定轉速
    if let Err(e) = spindle.set_rpm(1500) {
        println!("錯誤：{e}");
    }

    spindle.start();
    for r in [1500, 2800, 3500] {
        match spindle.set_rpm(r) {
            Ok(()) => println!("{spindle}"), // 用 Display
            Err(e) => println!("錯誤：{e}"),
        }
    }

    fan.start();
    fan.set_rpm(900).expect("風扇轉速在範圍內");
    println!("{fan}");
    println!("除錯輸出：{fan:?}"); // 用 derive(Debug)

    spindle.stop();
    println!("{spindle}，目前轉速 {}", spindle.rpm());

    // 下面這行無法編譯：rpm 是私有欄位
    // spindle.rpm = 99999;
}
