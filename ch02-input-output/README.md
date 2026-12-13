# 第 2 章：格式化輸出與輸入

> 本章目標：用 `println!`／`format!` 取代 `printf`／`cout`，用 `stdin().read_line` 讀取輸入，並第一次接觸 Rust 的 `Result`。

## 輸出：`printf`／`cout` → `println!`

| 需求 | C | C++ | Rust |
|---|---|---|---|
| 印出並換行 | `printf("%d\n", n);` | `cout << n << endl;` | `println!("{n}");` 或 `println!("{}", n);` |
| 不換行 | `printf("%d", n);` | `cout << n;` | `print!("{n}");` |
| 印到標準錯誤 | `fprintf(stderr, ...)` | `cerr << ...` | `eprintln!(...)` |
| 格式化成字串 | `sprintf`（小心溢位） | `ostringstream` | `let s = format!(...);` |

### 格式化語法

| 寫法 | 意義 |
|---|---|
| `{}` | 一般顯示（型態要實作 `Display`） |
| `{:?}` | 除錯顯示（陣列、`Vec`、`Option`、struct 都能印，型態要實作 `Debug`） |
| `{:#?}` | 漂亮排版的除錯顯示 |
| `{:.2}` | 小數兩位 |
| `{:8.3}`、`{:<10}`、`{:>10}`、`{:^10}` | 寬度、靠左、靠右、置中 |
| `{:08b}`、`{:x}`、`{:X}`、`{:o}`、`{:e}` | 二進位補零、十六進位、八進位、科學記號 |
| `{name}` | 直接帶入同名變數（Rust 2021） |
| `{0} {1} {0}` | 依位置重複使用參數 |

⚠️ 格式字串在**編譯時期**檢查：參數個數不對、型態不能顯示，都是編譯錯誤，不會像 C 一樣印出垃圾或當機。

💡 **比喻**：C 的 `printf` 像沒有型態檢查的函式，你說 `%d` 它就相信；Rust 的 `println!` 是巨集，在編譯時就把格式字串拆開、逐一核對每個參數。

範例：[examples/report.rs](examples/report.rs) 印出一張對齊的量測報表。

## 輸入：`scanf`／`cin` → `read_line`

```c
double v, r;
scanf("%lf %lf", &v, &r);         // 格式錯誤時 v、r 的值不確定
```

```rust
use std::io;

let mut line = String::new();
io::stdin().read_line(&mut line).expect("讀取失敗");   // 讀一整行（含換行）

let nums: Vec<&str> = line.split_whitespace().collect();
let v: f64 = nums[0].parse().expect("不是數字");
```

### 第一次見面：`Result`

`"3.3".parse::<f64>()` 不會直接回傳 `f64`，而是回傳 `Result<f64, ParseFloatError>`：

```rust
match "3.3V".parse::<f64>() {
    Ok(v)  => println!("電壓 {v}"),
    Err(e) => println!("格式錯誤：{e}"),      // invalid float literal
}
```

| 寫法 | 意思 |
|---|---|
| `x.unwrap()` | 錯誤就 panic（只適合寫範例或確定不會錯） |
| `x.expect("訊息")` | 同上，但 panic 時顯示你的訊息 |
| `match x { Ok(..) => .., Err(..) => .. }` | 兩種情況都處理 |
| `x?` | 錯誤就直接往上回傳（第 10 章） |

範例：[examples/ohmcalc.rs](examples/ohmcalc.rs) 歐姆定律計算機。

```bash
cargo run -p ch02-input-output --example ohmcalc                  # 自己輸入
echo "12 470" | cargo run -p ch02-input-output --example ohmcalc  # 用管線餵資料（Colab 用這種）
```

## 🔍 找錯誤

```rust
let line = String::new();
std::io::stdin().read_line(line);
let v = line.trim().parse().unwrap();
println!("電壓 = {:.2} V", v);
```

<details><summary>✅ 解答</summary>

1. `read_line` 要修改字串，所以變數要 `let mut line`，傳入時寫 `&mut line`。
2. `parse()` 不知道要轉成什麼型態，要寫 `let v: f64 = ...` 或 `parse::<f64>()`。
3. `read_line` 本身也回傳 `Result`，沒有處理會出現警告（`unused Result`）。

這三個問題全部都是**編譯時**就會被抓到的。
</details>

## 📝 練習

完成 [src/exercises.rs](src/exercises.rs)：

- `format_reading("電壓", 3.3, "V")` 回傳 `"電壓: 3.30 V"`
- `parse_vr("12 470")` 解析出電壓和電阻；格式錯誤或電阻 ≤ 0 時回傳 `Err`

```bash
cargo test -p ch02-input-output
```
