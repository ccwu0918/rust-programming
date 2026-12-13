//! 唯讀借用、可變借用與切片。
//!
//! cargo run -p ch04-ownership --example borrows

/// 唯讀借用：只看不改
fn average(samples: &[f64]) -> f64 {
    samples.iter().sum::<f64>() / samples.len() as f64
}

/// 可變借用：直接修改呼叫端的資料
fn remove_offset(samples: &mut [f64]) {
    let avg = average(samples); // &mut 可以暫時當成 & 使用
    for s in samples.iter_mut() {
        *s -= avg;
    }
}

fn main() {
    let mut samples = vec![1.62, 1.70, 1.58, 1.66, 1.64];

    // 同時有多個唯讀借用沒問題
    let r1 = &samples;
    let r2 = &samples;
    println!("平均 {:.3}，共 {} 點", average(r1), r2.len());

    // 唯讀借用用完之後，才能借出可變借用
    remove_offset(&mut samples);
    let shown: Vec<String> = samples.iter().map(|s| format!("{s:+.2}")).collect();
    println!("去除直流偏壓後：{shown:?}");

    // 切片：借用一部分，不複製
    let window = &samples[1..4];
    println!("第 1～3 點：{window:.2?}");

    // 借用規則擋下了「迭代器失效」：拿掉註解看看
    // let first = &samples[0];
    // samples.push(9.9);           // ❌ cannot borrow `samples` as mutable because it is also borrowed as immutable
    // println!("{first}");

    samples.push(9.9); // 沒有其他借用時就可以修改
    println!("最後一點：{:?}", samples.last());
}
