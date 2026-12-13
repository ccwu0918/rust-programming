# 第 10 章：錯誤處理與檔案讀寫

> 本章目標：熟練 `Result`、`?` 運算子與自訂錯誤型態，用 `std::fs`、`BufReader`、`BufWriter` 做一個資料記錄器，並學會用 `Read`／`Write` trait 讓程式容易測試。

## 兩種錯誤

| 種類 | 例子 | Rust 的處理方式 |
|---|---|---|
| **可以預期、可以處理**的錯誤 | 檔案不存在、格式錯誤、網路斷線 | 回傳 `Result<T, E>` |
| **程式本身有 bug** | 陣列越界、除以零、`unwrap` 一個 `None` | `panic!`，程式停止並顯示出錯位置 |

| | C | C++ | Rust |
|---|---|---|---|
| 回報錯誤 | 回傳 `-1`、設定 `errno` | `throw` | 回傳 `Err(e)` |
| 往上傳遞 | 每一層自己 `if (ret < 0) return ret;` | 自動往上丟 | `?` 一個字元 |
| 看得出哪裡會出錯嗎？ | 看得出，但常常忘了檢查 | 看不出來 | 看得出，而且編譯器逼你處理 |

## `?` 運算子

```rust
use std::fs;
use std::io;

fn read_first_line(path: &str) -> Result<String, io::Error> {
    let text = fs::read_to_string(path)?;          // 失敗就 return Err(e)
    Ok(text.lines().next().unwrap_or("").to_string())
}
```

`?` 等同於：

```rust
let text = match fs::read_to_string(path) {
    Ok(t) => t,
    Err(e) => return Err(e.into()),    // 注意：會自動用 From 轉換錯誤型態
};
```

## 自訂錯誤型態

一個函式可能有好幾種錯誤（讀檔失敗、格式錯誤、數值超出量程），用 enum 把它們列清楚：

```rust
#[derive(Debug)]
pub enum LogError {
    Io(std::io::Error),
    Format { line: usize, msg: String },
    Range { line: usize, volt: f64 },
}

impl std::fmt::Display for LogError { /* 每種錯誤怎麼顯示 */ }
impl std::error::Error for LogError {}

impl From<std::io::Error> for LogError {        // 有了這個，io::Error 就能直接用 ? 轉成 LogError
    fn from(e: std::io::Error) -> Self { LogError::Io(e) }
}
```

呼叫端可以用 `match` 針對不同錯誤做不同處理 —— 這比 C 的錯誤碼、C++ 的例外都清楚。實務上常用 `thiserror`、`anyhow` 兩個套件來省去這些樣板程式碼。

## 檔案讀寫對照

| C | Rust |
|---|---|
| `fopen("a.txt", "w")` | `File::create("a.txt")?` |
| `fopen("a.txt", "r")` | `File::open("a.txt")?` |
| `fopen("a.txt", "a")` | `OpenOptions::new().append(true).create(true).open("a.txt")?` |
| `fprintf(fp, ...)` | `writeln!(file, ...)?` |
| `fgets` 一行一行讀 | `for line in BufReader::new(file).lines() { let line = line?; }` |
| 整個檔讀進來 | `fs::read_to_string("a.txt")?` |
| `fclose(fp)` | 不用寫，`file` 離開作用域時自動關閉（Drop） |

## Read／Write trait：讓程式好測試

`File`、`Stdout`、`Vec<u8>`、網路連線都實作了 `std::io::Write`。函式接收泛型的 `W: Write`，就能寫到檔案、螢幕或記憶體：

```rust
fn write_log<W: Write>(w: &mut W, recs: &[Record]) -> io::Result<()> { ... }

write_log(&mut std::io::stdout(), &recs)?;   // 印在螢幕上
write_log(&mut File::create("log.csv")?, &recs)?;
let mut buf = Vec::new();
write_log(&mut buf, &recs)?;                 // 寫進記憶體，測試時用這個
```

💡 **比喻**：`Write` trait 就像示波器的 BNC 接頭。不管另一端接的是探棒、訊號產生器還是待測板，只要是 BNC 規格就能接。

範例：[examples/datalogger.rs](examples/datalogger.rs) 模擬 10 秒的電壓電流記錄，寫成 CSV 檔，再讀回來計算平均功率，最後示範各種錯誤的處理。

## 🔍 找錯誤

```rust
fn load(path: &str) -> Vec<f64> {
    let text = std::fs::read_to_string(path)?;
    text.lines().map(|l| l.parse().unwrap()).collect()
}
```

<details><summary>✅ 解答</summary>

1. 函式回傳 `Vec<f64>`，不是 `Result`，所以不能用 `?`（編譯錯誤：`the ? operator can only be used in a function that returns Result or Option`）。
2. `l.parse().unwrap()` 遇到格式錯誤的行會 panic，整個程式當掉。

改成 `fn load(path: &str) -> Result<Vec<f64>, Box<dyn std::error::Error>>`，並把 `unwrap()` 換成 `?`：`text.lines().map(|l| l.parse::<f64>()).collect::<Result<_, _>>()?`。
</details>

## 📝 練習

[src/types.rs](src/types.rs) 定義了 `Record` 和 `LogError`。請在 [src/exercises.rs](src/exercises.rs) 完成：

- `write_log`：把量測紀錄寫成 CSV（含表頭）
- `read_log`：讀回 CSV；格式錯誤回傳 `LogError::Format`，電壓超出量程回傳 `LogError::Range`

```bash
cargo test -p ch10-errors-files
```
