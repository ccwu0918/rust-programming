# 第 0 章：從 C／C++ 到 Rust — Cargo 與第一個程式

> 本章目標：裝好 Rust、用 Cargo 建立並執行專案，了解 Rust 想解決 C／C++ 的什麼問題。

## 為什麼資工系要學 Rust？

C／C++ 的效能無可取代，但 Microsoft 與 Google 都統計過：他們產品裡約 **70% 的嚴重安全漏洞**來自記憶體錯誤（越界、use-after-free、double free、資料競爭）。Rust 的目標是**和 C++ 一樣快，但在編譯時期就把這些錯誤擋下來**。Linux 核心、Android、Windows、Firefox、Cloudflare、AWS 都已經在正式產品中使用 Rust。

| | C | C++ | Rust |
|---|---|---|---|
| 記憶體管理 | `malloc`／`free` 自己管 | RAII、智慧指標 | **所有權系統**，編譯器保證不會洩漏或重複釋放 |
| 空指標 | `NULL`，忘了檢查就當機 | `nullptr` | **沒有 null**，用 `Option` 表達「可能沒有值」 |
| 錯誤處理 | 回傳錯誤碼 | 例外 | `Result` 型態＋`?` 運算子 |
| 資料競爭 | 執行時才發現（如果發現得了） | 同左 | **編譯錯誤** |
| 建置工具 | Makefile | CMake | Cargo（建置、測試、套件管理一次搞定） |
| 執行速度 | 最快 | 最快 | 與 C／C++ 同級，沒有垃圾回收 |

💡 **比喻**：C 像沒有編譯器警告的組合語言加強版，Rust 則像一位非常嚴格的助教：程式碼只要有一點可能出錯就不讓你交，但一旦編譯通過，大部分記憶體 bug 都已經不存在了。

## 安裝

- 自己的電腦：到 <https://rustup.rs> 依指示安裝，完成後輸入 `rustc --version` 與 `cargo --version` 確認。
- Colab：開啟本章筆記本，執行第一格就會自動安裝。

## Cargo：Rust 的建置工具

```bash
cargo new hello          # 建立新專案（產生 Cargo.toml 與 src/main.rs）
cargo run                # 編譯並執行
cargo build --release    # 最佳化編譯（相當於 gcc -O2）
cargo test               # 執行測試
cargo fmt                # 自動排版
cargo clippy             # 進階靜態檢查，會提出更好的寫法
```

本教材是一個 **workspace**（工作區），每一章是一個獨立的套件（crate）：

```bash
cargo run -p ch00-hello --example hello     # 執行第 0 章的 hello 範例
cargo test -p ch00-hello                    # 檢查第 0 章的練習
```

## 第一個 Rust 程式

**C**
```c
#include <stdio.h>
int main(void) {
    printf("Hello, 資工系!\n");
    return 0;
}
```

**C++**
```cpp
#include <iostream>
int main() {
    std::cout << "Hello, 資工系!" << std::endl;
}
```

**Rust**（[examples/hello.rs](examples/hello.rs)）
```rust
fn main() {
    println!("Hello, 資工系!");
}
```

| 觀念 | C／C++ | Rust |
|---|---|---|
| 引入函式庫 | `#include` | 標準函式庫常用功能自動可用；其他用 `use std::...` |
| 程式進入點 | `int main()` | `fn main()` |
| 印出文字 | `printf`／`cout` | `println!` —— 結尾的 `!` 表示這是**巨集**（macro），編譯時就會檢查格式字串 |
| 敘述結尾 | `;` | `;`（但「最後一個運算式不加分號」有特殊意義，第 3 章會講） |
| 中文字串 | 看編碼 | 原始碼與字串一律 UTF-8 |

## 函式庫 crate 與模組

- 一個 crate 可以是**執行檔**（有 `src/main.rs`）或**函式庫**（有 `src/lib.rs`）。
- 函式、型態預設是**私有**的，要給外部使用必須加 `pub`。
- 不需要標頭檔：`mod` 宣告子模組，`use` 引入名稱。

| C／C++ | Rust |
|---|---|
| `.h`＋`.c`／`.cpp` | 只有 `.rs` |
| `static` 函式（檔案內可見） | 預設就是私有 |
| 標頭檔裡的公開宣告 | `pub fn` |
| Makefile／CMake | `Cargo.toml` |
| 第三方函式庫要自己下載編譯 | 在 `Cargo.toml` 加一行，Cargo 自動從 crates.io 下載 |

## 🔍 找錯誤

```rust
fn main() {
    let name = "資工系"
    println("Hello, {}!", name);
}
```

<details><summary>✅ 解答</summary>

1. `let name = "資工系"` 少了分號。
2. `println` 是巨集，要寫成 `println!`。

Rust 編譯器的錯誤訊息非常詳細，常常會直接告訴你「help: add `!`」。遇到編譯錯誤時，**先仔細讀完錯誤訊息**，這是學 Rust 最重要的習慣。
</details>

## 📝 練習

打開 [src/exercises.rs](src/exercises.rs)，把 `todo!()` 換成你的程式碼，然後執行：

```bash
cargo test -p ch00-hello
```

全部顯示 `ok` 就代表通過。
