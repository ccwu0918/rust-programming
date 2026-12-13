# 第 1 章：變數、資料型態與運算子

> 本章目標：理解 Rust 變數預設不可變、型態轉換一定要明確，以及整數溢位在 Rust 裡會發生什麼事。

## 變數預設不可變

```c
int count = 0;
count = count + 1;          // C：隨時可以改
```

```rust
let count = 0;
count = count + 1;          // ❌ 編譯錯誤：cannot assign twice to immutable variable

let mut count = 0;          // 要修改就必須加 mut
count += 1;                 // ✅
```

| C／C++ | Rust | 說明 |
|---|---|---|
| `const int n = 5;` | `let n = 5;` | Rust 的 `let` 預設就是「不能再改」 |
| `int n = 5;` | `let mut n = 5;` | 要改才加 `mut`，讓「會變的東西」一眼就看得出來 |
| `int n;`（值不確定） | `let n: i32;` | 可以先宣告，但**用之前一定要給值**，否則編譯錯誤 |
| `#define MAX 100` | `const MAX: i32 = 100;` | 常數一定要寫型態 |
| — | 變數遮蔽（shadowing） | 可以用 `let x = ...` 再宣告同名變數，常用在型態轉換後沿用名稱 |

## 資料型態對照

| 用途 | C／C++ | Rust |
|---|---|---|
| 有號整數 | `int8_t`～`int64_t` | `i8`、`i16`、`i32`、`i64`、`i128` |
| 無號整數 | `uint8_t`～`uint64_t` | `u8`、`u16`、`u32`、`u64`、`u128` |
| 指標大小的整數（陣列索引） | `size_t` | `usize`（索引一定要用它） |
| 浮點數 | `float`、`double` | `f32`、`f64` |
| 布林 | `bool` | `bool`，**不能**用 0／1 代替 |
| 字元 | `char`（1 位元組） | `char`（4 位元組，一個 Unicode 字元，例如 `'資'`） |
| 字串 | `char*`、`std::string` | `&str`（字串切片）、`String`（第 5 章） |

整數字面值可以加型態後綴與底線：`1_000_000u32`、`0b1010_0101u8`、`0xFFu8`。

### ⚠️ 沒有隱式型態轉換

```rust
let ms: u32 = 250;
let sec: f64 = ms / 1000.0;         // ❌ 編譯錯誤：u32 不能除以浮點數
let sec: f64 = ms as f64 / 1000.0;  // ✅ 用 as 明確轉型
```

```rust
let big: i32 = 300;
let small = big as u8;              // 44：as 會截斷，不會報錯 —— 跟 C 的強制轉型一樣危險
let checked = u8::try_from(big);    // Err(...)：安全的轉換會告訴你失敗
```

💡 **比喻**：C 會偷偷幫你把 `int` 塞進 `char`，掉了幾個位元也不吭一聲；Rust 要你親口說出「我知道會截斷」（`as`），或者用 `try_from` 讓它幫你檢查。

## 整數溢位

| | C／C++ | Rust |
|---|---|---|
| 有號整數溢位 | **未定義行為**，編譯器可以做任何事 | Debug 模式：**panic**（程式停下並指出哪一行）；Release 模式：繞回（wrap） |
| 想要繞回 | 用無號整數 | `a.wrapping_add(b)` |
| 想要檢查 | 自己寫 | `a.checked_add(b)` 回傳 `Option`；`a.saturating_add(b)` 停在最大值 |

## 運算子

算術、比較、邏輯運算子跟 C 一樣。差別在：

| | C／C++ | Rust |
|---|---|---|
| `i++`、`++i` | 有 | **沒有**，寫 `i += 1` |
| 三元運算子 `a ? b : c` | 有 | 沒有，`if` 本身就是運算式：`let x = if a { b } else { c };` |
| 次方 | `pow(x, y)` | `x.pow(3)`（整數）、`x.powf(0.5)`、`x.powi(2)`（浮點數） |
| 數學函式 | `sqrt(x)`、`fabs(x)` | 方法呼叫：`x.sqrt()`、`x.abs()`、`x.log10()` |
| 常數 π | `M_PI` | `std::f64::consts::PI` |

### 位元運算 — 系統程式與嵌入式必備

| 運算 | C／C++ | Rust |
|---|---|---|
| AND／OR／XOR | `&`、`\|`、`^` | 相同 |
| NOT | `~x` | `!x`（對整數是位元反相） |
| 左右移 | `<<`、`>>` | 相同；移位數超過位元數會 panic（C 是未定義行為） |
| 計算 1 的個數 | `__builtin_popcount` | `x.count_ones()` |

範例：

- [examples/register.rs](examples/register.rs)：用 `u8` 模擬 8 個 LED 的 GPIO 暫存器
- [examples/overflow.rs](examples/overflow.rs)：整數溢位的四種處理方式

```bash
cargo run -p ch01-types-operators --example register
```

## 🔍 找錯誤

```rust
fn main() {
    let total = 0;
    for i in 1..=10 {
        total += i;
    }
    let avg = total / 10.0;
    println!("{avg}");
}
```

<details><summary>✅ 解答</summary>

1. `total` 沒有加 `mut`，不能 `+=`。
2. `total` 是整數，不能除以 `10.0`，要寫 `total as f64 / 10.0`。

修好後是 `let mut total = 0;` 和 `let avg = total as f64 / 10.0;`。
</details>

## 📝 練習

完成 [src/exercises.rs](src/exercises.rs)：

- `current(v, r)`：歐姆定律 I = V / R
- `set_bit`、`clear_bit`、`test_bit`：操作 8 位元暫存器的第 n 個位元
- `average_u8`：計算多個 `u8` 的平均，**不能溢位**

```bash
cargo test -p ch01-types-operators
```
