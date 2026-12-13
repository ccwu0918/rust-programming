//! 一天 24 小時的用電量：固定大小的陣列與迭代器。
//!
//! cargo run -p ch05-collections --example kwh

fn main() {
    let kwh: [f64; 24] = [
        0.3, 0.3, 0.2, 0.2, 0.2, 0.3, 0.8, 1.5, 1.2, 0.9, 0.8, 0.9, //
        1.3, 1.0, 0.9, 0.9, 1.1, 1.6, 2.4, 2.8, 2.5, 1.9, 1.1, 0.6,
    ];

    let total: f64 = kwh.iter().sum();
    // max_by 需要比較函式，因為 f64 可能是 NaN，不能直接比大小
    let (peak, peak_kwh) = kwh
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .expect("陣列不是空的");
    println!("全天用電 {total:.1} 度，尖峰在 {peak:02}:00（{peak_kwh:.1} 度）");

    for (h, e) in kwh.iter().enumerate() {
        let bar = "█".repeat((e * 10.0) as usize);
        println!("{h:02} | {bar} {e:.1}");
    }

    // 安全的存取：get 回傳 Option
    println!("kwh.get(5)  = {:?}", kwh.get(5));
    println!("kwh.get(30) = {:?}", kwh.get(30));
    // kwh[30] 這種常數越界會直接編譯錯誤；執行期才知道的索引越界會 panic
}
