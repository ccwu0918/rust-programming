# 第 8 章：enum 與模式比對 — 沒有 null 的世界

> 本章目標：Rust 的 `enum` 比 C 的 `enum` 強大得多 —— 每個成員可以帶資料。學會用 `Option` 取代空指標、用 `match` 拆解 enum，這是寫出地道 Rust 程式碼的關鍵。

## C 的 enum 只是整數

```c
enum State { IDLE, RUNNING, FAULT };       // 其實就是 0、1、2
enum State s = 7;                          // C 不會阻止你
```

要「狀態＋附帶資料」，C 只能用 struct 加 union，再自己記得哪個欄位有效：

```c
struct Command {
    enum { START, STOP, SET_RPM } kind;
    int rpm;                   // 只有 kind == SET_RPM 時才有意義，其他時候是垃圾
};
```

## Rust 的 enum：每個成員可以帶不同的資料

```rust
enum Command {
    Start,
    Stop,
    SetRpm(u32),                         // 帶一個 u32
    Move { x: i32, y: i32 },             // 帶具名欄位
}

let cmd = Command::SetRpm(1500);
```

用 `match` 拆開，而且**必須處理每一種成員**：

```rust
match cmd {
    Command::Start => println!("啟動"),
    Command::Stop => println!("停止"),
    Command::SetRpm(r) => println!("轉速設為 {r}"),     // 同時取出裡面的資料
    Command::Move { x, y } => println!("移動到 ({x}, {y})"),
}
```

新增一種 `Command` 成員之後，所有沒處理到它的 `match` 都會編譯失敗 —— 編譯器幫你找出每一個需要修改的地方。這在 C 的 switch 裡完全做不到。

## Option：取代空指標

Rust **沒有 null**。「可能沒有值」用 `Option<T>` 表達：

```rust
enum Option<T> {
    Some(T),
    None,
}
```

```c
double *find_peak(double *xs, int n);   // C：回傳 NULL 代表找不到，呼叫端常忘了檢查
```

```rust
fn find_peak(xs: &[f64]) -> Option<f64>   // Rust：型態就寫明「可能沒有」
```

`Option<f64>` 不能直接當 `f64` 用，一定要先處理 `None` 的情況：

| 寫法 | 意思 |
|---|---|
| `match x { Some(v) => .., None => .. }` | 兩種都處理 |
| `if let Some(v) = x { .. }` | 只關心有值的情況 |
| `let Some(v) = x else { return; };` | 沒值就提早離開 |
| `x.unwrap_or(0.0)` | 沒值時用預設值 |
| `x.map(\|v\| v * 2.0)` | 有值才轉換 |
| `x?` | 在回傳 `Option` 的函式裡：沒值就直接回傳 `None` |

Tony Hoare（發明 null 的人）稱 null 為他的「十億美元錯誤」。Rust 用 `Option` 讓這類錯誤在編譯時就消失。

## 模式比對的各種寫法

```rust
match reading {
    None => "感測器沒有回應",
    Some(v) if v < 0.0 => "數值異常",       // guard
    Some(0.0..=3.3) => "正常範圍",           // 範圍
    Some(_) => "超出量程",
}

let (volt, amp) = (3.3, 0.02);               // 解構 tuple
let [first, .., last] = [1, 2, 3, 4, 5];     // 解構陣列
```

💡 **比喻**：C 的指標像一個可能空著的插座，你插下去才知道有沒有電；`Option` 像有指示燈的插座，有電沒電一看就知道，而且 Rust 規定你插之前一定要先看燈。

範例：

- [examples/commands.rs](examples/commands.rs)：解析控制指令並驅動狀態機（enum 帶資料、match）
- [examples/sensors.rs](examples/sensors.rs)：可能失效的感測器讀值（Option、if let、let-else）

## 🔍 找錯誤

```rust
fn average(xs: &[f64]) -> f64 {
    let max = xs.iter().cloned().reduce(f64::max);
    let sum: f64 = xs.iter().sum();
    sum / xs.len() as f64 + max * 0.0
}
```

<details><summary>✅ 解答</summary>

`reduce` 回傳 `Option<f64>`（切片可能是空的），`max * 0.0` 會編譯錯誤：`cannot multiply Option<f64> by {float}`。Rust 強迫你決定空切片時要怎麼辦：用 `match`、`unwrap_or`，或讓函式本身回傳 `Option<f64>`。這裡另一個隱藏問題是：空切片時 `sum / 0` 會得到 `NaN`。
</details>

## 📝 練習

[src/types.rs](src/types.rs) 定義了 `Command` enum。請在 [src/exercises.rs](src/exercises.rs) 完成：

- `parse_command`：把文字指令解析成 `Command`，看不懂的回傳 `None`
- `describe`：用 `match` 描述每一種指令
- `average_valid`：計算一串 `Option<f64>` 中有效讀值的平均

```bash
cargo test -p ch08-enums-matching
```
