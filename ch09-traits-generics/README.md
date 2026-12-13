# 第 9 章：trait 與泛型 — 沒有繼承的物件導向

> 本章目標：Rust 沒有繼承。學會用 **trait** 定義共同行為、用 **trait 物件**（`dyn Trait`）做執行期多型、用**泛型**寫出可以處理多種型態的函式。

## C++ 的多型

```cpp
class Component {
public:
    virtual double reactance(double f) const = 0;   // 純虛擬函式
    virtual ~Component() = default;
};
class Inductor : public Component {
    double L;
public:
    double reactance(double f) const override { return 2 * M_PI * f * L; }
};
```

## Rust 的 trait

```rust
trait Component {
    fn reactance(&self, freq: f64) -> f64;           // 必須實作
    fn name(&self) -> String { "元件".to_string() }  // 預設實作，可以覆寫
}

struct Inductor { l: f64 }

impl Component for Inductor {                        // 明確宣告「Inductor 實作 Component」
    fn reactance(&self, freq: f64) -> f64 {
        2.0 * std::f64::consts::PI * freq * self.l
    }
}
```

| C++ | Rust |
|---|---|
| 抽象類別、純虛擬函式 | `trait` |
| `class D : public B` | `impl Trait for Type` |
| 虛擬函式的預設實作 | trait 方法的預設實作 |
| 繼承資料欄位 | **沒有**；用組合（把另一個 struct 放在欄位裡） |
| `Base* p = new Derived;` | `Box<dyn Trait>` 或 `&dyn Trait`（trait 物件） |
| 樣板 `template<typename T>` | 泛型 `fn f<T: Trait>(x: T)` |
| C++20 concepts | trait bound（`T: Display + Clone`） |
| `operator+`、`operator==` | 實作 `std::ops::Add`、`PartialEq` trait |

## 兩種多型

**1. 泛型（靜態分派）**：編譯時就知道型態，為每個型態各產生一份程式碼，跟 C++ 樣板一樣快。

```rust
fn print_reactance<T: Component>(c: &T, f: f64) {
    println!("{:.2} Ω", c.reactance(f));
}
// 簡寫：fn print_reactance(c: &impl Component, f: f64)
```

**2. trait 物件（動態分派）**：執行時才決定呼叫哪個實作，跟 C++ 的 `virtual` 一樣透過虛擬函式表（vtable）。需要把不同型態放在同一個集合裡時使用：

```rust
let parts: Vec<Box<dyn Component>> = vec![
    Box::new(Resistor { r: 100.0 }),
    Box::new(Inductor { l: 10e-3 }),
];
for p in &parts {
    println!("{}", p.reactance(1000.0));
}
```

| | 泛型 `T: Trait` | trait 物件 `dyn Trait` |
|---|---|---|
| 決定時機 | 編譯時 | 執行時 |
| 效能 | 可以內聯，最快 | 多一次間接呼叫 |
| 一個 Vec 放多種型態 | ❌ | ✅ |
| 類比 | C++ 樣板 | C++ 虛擬函式 |

## 標準函式庫的重要 trait

| trait | 作用 | 通常怎麼得到 |
|---|---|---|
| `Debug` | `{:?}` | `#[derive(Debug)]` |
| `Display` | `{}` | 自己實作 |
| `Clone`、`Copy` | 複製 | derive |
| `PartialEq`、`PartialOrd` | `==`、`<` | derive |
| `Default` | 預設值 | derive |
| `Add`、`Sub`、`Mul`… | `+`、`-`、`*` 運算子多載 | 自己實作（第 11 章） |
| `From`／`Into` | 型態轉換 | 自己實作 |
| `Iterator` | 可以用在 `for` 迴圈 | 實作 `next` |
| `Drop` | 離開作用域時收尾 | 自己實作 |

💡 **比喻**：trait 像 USB 規格。滑鼠、隨身碟、鍵盤彼此沒有「血緣關係」，但只要都實作了 USB 規格，就能插進同一個插槽。C++ 的繼承比較像「所有 USB 裝置都必須是同一家工廠的產品」。

範例：

- [examples/impedance.rs](examples/impedance.rs)：R、L、C 的交流電抗（trait、`Box<dyn Trait>`、泛型）
- [examples/generics.rs](examples/generics.rs)：泛型函式、trait bound 與預設方法

## 🔍 找錯誤

```rust
fn largest<T>(xs: &[T]) -> T {
    let mut best = xs[0];
    for &x in xs {
        if x > best { best = x; }
    }
    best
}
```

<details><summary>✅ 解答</summary>

編譯器不知道 `T` 能不能用 `>` 比較，也不知道 `T` 能不能被複製出切片。要加上 trait bound：`fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T`。這就是 C++ 樣板和 Rust 泛型最大的差別：C++ 要等到實際使用時才報錯（而且錯誤訊息很長），Rust 在定義泛型函式時就要求你寫清楚需要哪些能力。另外，空切片時 `xs[0]` 會 panic，更好的設計是回傳 `Option<T>`。
</details>

## 📝 練習

[src/types.rs](src/types.rs) 定義了 `Component` trait 和三種元件。請在 [src/exercises.rs](src/exercises.rs)：

- 為 `Resistor`、`Inductor`、`Capacitor` 實作 `Component`
- `total_reactance`：串聯元件的總電抗（使用 trait 物件）
- `largest`：泛型函式，回傳切片中最大的值

```bash
cargo test -p ch09-traits-generics
```
