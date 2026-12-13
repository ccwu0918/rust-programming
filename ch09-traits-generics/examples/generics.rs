//! 泛型函式、trait bound、為自訂型態實作標準 trait。
//!
//! cargo run -p ch09-traits-generics --example generics

use std::fmt::Display;

/// 泛型＋trait bound：T 必須能比較大小、能複製
fn largest<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    let mut iter = xs.iter().copied();
    let mut best = iter.next()?; // 空切片直接回傳 None
    for x in iter {
        if x > best {
            best = x;
        }
    }
    Some(best)
}

/// 多個 bound 可以寫在 where 子句裡，比較好讀
fn report<T>(label: &str, items: &[T])
where
    T: Display,
{
    let joined: Vec<String> = items.iter().map(|x| x.to_string()).collect();
    println!("{label}：{}", joined.join("、"));
}

/// 自訂型態：derive 常用 trait，就能比較、排序、印出
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Celsius(f64);

impl Display for Celsius {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

/// 實作 From：讓型態之間可以互相轉換
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    // 同一個泛型函式，處理不同型態
    println!("最大整數：{:?}", largest(&[3, 17, 8]));
    println!("最大電壓：{:?}", largest(&[3.3, 5.0, 1.8]));
    println!("最大字元：{:?}", largest(&['資', '工', '系']));
    println!("空切片：{:?}", largest::<i32>(&[]));

    let temps = [Celsius(25.4), Celsius(31.2), Celsius(18.9)];
    println!("最高溫：{:?}", largest(&temps));
    report("各點溫度", &temps);
    report("電阻值", &[100, 220, 470]);

    let f: Fahrenheit = Celsius(100.0).into(); // 有 From 就自動有 Into
    println!("100°C = {}°F", f.0);
}
