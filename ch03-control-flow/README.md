# 第 3 章：流程控制

> 本章目標：Rust 的 `if`、`match`、`loop` 都是**運算式**（會產生值）；`match` 必須涵蓋所有情況，取代了容易出錯的 `switch`。

## 運算式與敘述：分號的意義

```rust
fn square(x: i32) -> i32 {
    x * x          // 最後一行不加分號＝這就是回傳值
}
```

在 Rust 裡，**區塊 `{ }` 最後一個沒有分號的運算式，就是整個區塊的值**。所以 `if` 可以直接用來給值，取代 C 的三元運算子：

```c
const char *led = (v >= 3.4) ? "黃燈" : "紅燈";     // C
```

```rust
let led = if v >= 3.4 { "黃燈" } else { "紅燈" };   // Rust：兩個分支的型態必須相同
```

## if

```rust
if v >= 4.0 {              // 條件不加括號，大括號一定要有
    println!("滿電");
} else if v >= 3.4 {
    println!("正常");
}
```

⚠️ 條件一定要是 `bool`。C 的 `if (count)`、`if (ptr)` 在 Rust 要寫成 `if count != 0`、`if let Some(p) = ptr`。
⚠️ C 經典錯誤 `if (v = 0)` 在 Rust 是編譯錯誤。

## match：更強大的 switch

```rust
let digit = match color {
    "黑" => 0,
    "棕" => 1,
    "紅" => 2,
    _ => -1,               // _ 是「其他所有情況」
};
```

| | C／C++ `switch` | Rust `match` |
|---|---|---|
| 結束一個分支 | 要寫 `break`，忘了就穿透 | 不會穿透 |
| 沒列出的情況 | 默默略過 | **編譯錯誤**（必須窮盡所有可能，不然就寫 `_`） |
| 可比對的東西 | 整數、字元 | 字串、範圍 `1..=9`、多個值 `1 \| 2`、tuple、enum、struct |
| 附加條件 | 無 | guard：`x if x > 100 =>` |
| 產生值 | 不行 | 可以，整個 `match` 是運算式 |

```rust
let level = match v {
    x if x >= 4.0 => "滿電",
    x if x >= 3.4 => "正常",
    _ => "請充電",
};

let kind = match code {
    0 => "成功",
    1..=99 => "警告",          // 範圍
    100 | 200 | 300 => "已知錯誤",
    _ => "未知",
};
```

💡 **比喻**：C 的 switch 像一排沒有隔板的抽屜，打開第 2 格東西會一路掉到最後一格；Rust 的 match 每一格都有隔板，而且編譯器會檢查你有沒有漏掉哪一格。

## 迴圈

| C／C++ | Rust |
|---|---|
| `for (int i = 0; i < 10; i++)` | `for i in 0..10`（不含 10） |
| `for (int i = 1; i <= 10; i++)` | `for i in 1..=10`（含 10） |
| `for (int i = 9; i >= 0; i--)` | `for i in (0..10).rev()` |
| `for (auto x : vec)` | `for x in &vec` |
| `while (v < 4.9)` | `while v < 4.9` |
| `while (1)`、`for (;;)` | `loop`，而且可以 `break 值;` 回傳結果 |
| `do { ... } while (cond);` | `loop { ...; if !cond { break; } }` |

```rust
let mut tries = 0;
let result = loop {
    tries += 1;
    if self_test() { break tries; }       // loop 可以帶值離開
};
```

跳出外層迴圈用**標籤**：

```rust
'outer: for row in 0..8 {
    for col in 0..8 {
        if fault(row, col) {
            break 'outer;
        }
    }
}
```

範例：

- [examples/battery.rs](examples/battery.rs)：鋰電池電量指示（if 運算式、match guard）
- [examples/colorcode.rs](examples/colorcode.rs)：電阻色碼（match 字串）
- [examples/rccharge.rs](examples/rccharge.rs)：RC 充電模擬（while、loop 帶值）
- [examples/ledmatrix.rs](examples/ledmatrix.rs)：8×8 LED 點矩陣（巢狀迴圈、標籤 break）

## 🔍 找錯誤：漏掉的情況

```rust
fn grade(score: u32) -> &'static str {
    match score {
        90..=100 => "A",
        80..=89 => "B",
        60..=79 => "C",
        0..=59 => "F",
    }
}
```

<details><summary>✅ 解答</summary>

編譯錯誤：`non-exhaustive patterns: 101_u32..=u32::MAX not covered`。`u32` 可能大於 100，Rust 要求每一種可能的值都有對應的分支。加上 `_ => "無效分數"` 即可。

這正是 Rust 和 C 最大的差別之一：C 的 switch 漏了情況只會默默什麼都不做，Rust 會在編譯時就告訴你漏了哪些值。
</details>

## 📝 練習

完成 [src/exercises.rs](src/exercises.rs)：

- `battery_level`：依鋰電池電壓回傳狀態字串
- `color_digit`：電阻色碼顏色 → 數字，不認識的顏色回傳 `None`（第一次用到 `Option`）
- `is_leap_year`：判斷閏年
- `time_constants_to`：RC 電路至少要幾個時間常數 τ，電容電壓才會達到指定百分比

```bash
cargo test -p ch03-control-flow
```
