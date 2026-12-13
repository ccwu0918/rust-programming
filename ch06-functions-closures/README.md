# 第 6 章：函式、Result 與閉包

> 本章目標：用 `Result` 取代 C 的「錯誤碼＋輸出參數」，了解 Rust 為什麼沒有預設參數和函式多載，並學會閉包（closure）與 `Drop`。

## 基本語法

```c
double power(double v, double i) { return v * i; }
```

```rust
fn power(v: f64, i: f64) -> f64 {
    v * i                       // 最後一個運算式就是回傳值，不用寫 return
}
```

- 每個參數都要寫型態，回傳型態寫在 `->` 後面。
- 不需要事先宣告函式原型。
- 要提早離開時才寫 `return x;`。

## 回傳多個值：tuple

```rust
fn current_and_power(v: f64, r: f64) -> (f64, f64) {
    let i = v / r;
    (i, v * i)
}

let (i, p) = current_and_power(12.0, 470.0);   // 解構
```

## 錯誤處理：`Result<T, E>`

```c
int divider(double vin, double r1, double r2, double *vout) {
    if (r1 + r2 == 0) return -1;      // 錯誤碼，呼叫端常常忘了檢查
    *vout = vin * r2 / (r1 + r2);
    return 0;
}
```

```rust
fn divider(vin: f64, r1: f64, r2: f64) -> Result<f64, String> {
    if r1 + r2 == 0.0 {
        return Err("電阻總和不能是 0".to_string());
    }
    Ok(vin * r2 / (r1 + r2))
}

match divider(5.0, 10e3, 10e3) {
    Ok(v) => println!("輸出 {v} V"),
    Err(e) => println!("錯誤：{e}"),
}
```

`Result` 是一個 enum（第 8 章詳細介紹），值不是 `Ok(...)` 就是 `Err(...)`。**你沒辦法不處理錯誤就直接拿到裡面的 `f64`**，編譯器會逼你面對。

### `?` 運算子

在回傳 `Result` 的函式裡，`?` 的意思是「成功就取出值，失敗就直接把錯誤往上回傳」：

```rust
fn read_voltage(s: &str) -> Result<f64, std::num::ParseFloatError> {
    let v: f64 = s.trim().parse()?;     // 解析失敗會直接 return Err(...)
    Ok(v * 1.02)
}
```

## 沒有預設參數，也沒有函式多載

| C++ 功能 | Rust 的替代做法 |
|---|---|
| 預設參數 `loss(double i, double r = 0.5)` | 寫兩個名字不同的函式，或傳入 `Option<f64>`／設定 struct |
| 函式多載 `parallel(r1, r2)`、`parallel(r1, r2, r3)` | 傳入切片 `parallel(&[r1, r2, r3])` |
| 函式多載 `area(int)`、`area(double)` | 泛型或 trait（第 9 章） |
| 可變參數 `printf(...)` | 只有巨集可以（`println!`、`vec!`） |

💡 **比喻**：C++ 的多載像同一個名字的 IC 有好幾種腳位版本，要看你插哪個座才知道用到哪一個；Rust 堅持一個名字只有一種用法，讀程式的人永遠知道呼叫到誰。

## 閉包

閉包是可以「捕捉」周圍變數的匿名函式，語法是 `|參數| 運算式`：

```rust
let gain = 1.02;
let offset = -0.05;
let calibrate = |raw: f64| raw * gain + offset;     // 捕捉了 gain 和 offset
println!("{}", calibrate(3.3));
```

函式可以回傳閉包，回傳型態寫 `impl Fn(f64) -> f64`：

```rust
fn make_calibrator(gain: f64, offset: f64) -> impl Fn(f64) -> f64 {
    move |raw| raw * gain + offset      // move：把 gain、offset 的所有權搬進閉包
}
```

| trait | 閉包可以…… | 可以呼叫幾次 |
|---|---|---|
| `Fn` | 唯讀使用捕捉的變數 | 很多次 |
| `FnMut` | 修改捕捉的變數（例如計數器） | 很多次 |
| `FnOnce` | 把捕捉的變數移走 | 一次 |

## Drop：離開作用域時自動收尾

Rust 沒有 Go 的 `defer`，也沒有 C++ 的解構子語法，但有同樣功能的 `Drop` trait：

```rust
struct PowerGuard(&'static str);

impl Drop for PowerGuard {
    fn drop(&mut self) {
        println!("關閉 {} 電源", self.0);   // 不管怎麼離開作用域都會執行
    }
}
```

檔案、網路連線、鎖都是靠 `Drop` 自動關閉，這就是 Rust 不需要 `fclose`、`free` 的原因。

範例：

- [examples/divider.rs](examples/divider.rs)：分壓電路（Result、tuple、`?`）
- [examples/parallel.rs](examples/parallel.rs)：並聯電阻（用切片取代多載）
- [examples/calibrate.rs](examples/calibrate.rs)：感測器校正（閉包、Drop）

## 🔍 找錯誤

```rust
fn half(x: f64) -> f64 {
    x / 2.0;
}
```

<details><summary>✅ 解答</summary>

最後一行多了分號，`x / 2.0;` 變成「敘述」，函式就沒有回傳任何值（回傳 `()`），和宣告的 `f64` 不符，編譯錯誤 `mismatched types`。Rust 的編譯器甚至會提示：`help: remove this semicolon to return this value`。
</details>

## 📝 練習

完成 [src/exercises.rs](src/exercises.rs)：

- `divider`：分壓電路，電阻不合理時回傳 `Err`
- `parallel`：任意個電阻並聯（傳入切片），空的或有電阻 ≤ 0 時回傳 `Err`
- `make_calibrator`：回傳一個校正用的閉包
- `parse_and_scale`：用 `?` 運算子串接解析與計算

```bash
cargo test -p ch06-functions-closures
```
