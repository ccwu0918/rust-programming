//! 移動（move）、複製（Copy）與 clone。
//!
//! cargo run -p ch04-ownership --example moves

fn consume(label: String) {
    println!("  consume 收到 {label:?}，函式結束時它會被釋放");
}

fn make_label(name: &str) -> String {
    format!("{name}-校正後") // 回傳 String：把所有權交給呼叫端
}

fn main() {
    // Copy 型態：指定時複製，原變數仍可用
    let a = 3.3;
    let b = a;
    println!("f64 是 Copy：a = {a}, b = {b}");

    // String 擁有 heap 記憶體：指定時移動
    let s = String::from("ADC0");
    let t = s;
    // println!("{s}");  // ❌ 拿掉註解看看：borrow of moved value: `s`
    println!("String 移動給 t：{t}");

    // 要保留原本的，就明確 clone（真的複製一份 heap 資料）
    let u = t.clone();
    println!("clone 之後兩個都能用：t = {t}, u = {u}");

    // 傳給函式也會移動
    consume(u);
    // println!("{u}");  // ❌ u 已經被移進 consume 了

    // 函式回傳值會把所有權交出來
    let label = make_label("VREF");
    println!("拿到函式回傳的所有權：{label}");

    // 作用域結束時自動釋放（Drop），順序與建立相反
    {
        let _inner = String::from("暫時的緩衝區");
        println!("進入內層作用域");
    } // _inner 在這裡被釋放，不需要 free
    println!("離開內層作用域");
}
