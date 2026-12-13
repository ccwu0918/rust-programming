# rust-programming：大學部資工系 Rust 程式設計教材

國立金門大學 資訊工程學系 大學部 Rust 程式設計課程教材。以學生已經學過的 C／C++ 為起點，每個主題都用「C 怎麼寫、C++ 怎麼寫、Rust 怎麼寫」對照講解，重點放在 Rust 最獨特、也最有價值的部分：所有權與借用、`Option`／`Result`、trait 與無懼並行。每章都有可執行的範例與自動測試的練習題，也能直接在 Google Colab 上課。

- **作者**：吳佳駿 教授（國立金門大學 資訊工程學系）
- **使用對象**：大學部資工系學生，已修過 C 與 C++ 程式設計（C／C++ 教材可參考 [FS712-C](https://github.com/ccwu0918/FS712-C)、[F0713-CPlusPlus](https://github.com/ccwu0918/F0713-CPlusPlus)）
- **Rust 版本**：stable 1.80 以上，edition 2021；不需要任何第三方套件

## 章節

| 章 | 主題 | 對應的 C／C++ 觀念 | Colab |
|---|---|---|---|
| [00](ch00-hello) | Cargo 與第一個程式 | `#include`、`main`、Makefile／CMake | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch00-hello.ipynb) |
| [01](ch01-types-operators) | 變數、型態、運算子、溢位 | `const`、隱式轉型、未定義行為 | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch01-types-operators.ipynb) |
| [02](ch02-input-output) | 格式化輸出與輸入 | `printf`／`scanf`、`cout`／`cin` | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch02-input-output.ipynb) |
| [03](ch03-control-flow) | 流程控制、運算式、match | `?:`、switch 穿透、`do-while` | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch03-control-flow.ipynb) |
| [04](ch04-ownership) | ⭐ 所有權與借用 | `malloc`／`free`、懸空指標、參考 | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch04-ownership.ipynb) |
| [05](ch05-collections) | 陣列、Vec、字串、HashMap、迭代器 | 陣列越界、`vector`、`char*`、`std::map` | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch05-collections.ipynb) |
| [06](ch06-functions-closures) | 函式、Result、閉包、Drop | 錯誤碼、預設參數、多載、lambda、解構子 | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch06-functions-closures.ipynb) |
| [07](ch07-structs-impl) | struct 與 impl | `class`、建構子、`private`／`public` | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch07-structs-impl.ipynb) |
| [08](ch08-enums-matching) | ⭐ enum、Option 與模式比對 | `enum`、`union`、`NULL` | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch08-enums-matching.ipynb) |
| [09](ch09-traits-generics) | trait 與泛型 | 繼承、`virtual`、樣板 | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch09-traits-generics.ipynb) |
| [10](ch10-errors-files) | 錯誤處理與檔案 | `errno`、例外、`fopen`／`fstream` | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch10-errors-files.ipynb) |
| [11](ch11-project-rlc) | 綜合專題：RLC 電路分析器 | 運算子多載、`std::complex` | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch11-project-rlc.ipynb) |
| [12](ch12-concurrency) | （進階）無懼並行 | pthread、`std::thread`、mutex | [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/ccwu0918/rust-programming/blob/main/notebooks/ch12-concurrency.ipynb) |

⭐ 是 Rust 特有、C／C++ 沒有直接對應的章節，建議多花一些時間。

本專案是一個 Cargo workspace，每一章是一個獨立的 crate：

```
chXX-主題/
├── README.md            # 講義：C／C++／Rust 對照、範例說明、🔍 找錯誤小測驗
├── examples/*.rs        # 可執行的範例：cargo run -p chXX-主題 --example 名稱
├── src/
│   ├── lib.rs           # 依 feature 切換作答或參考解答（不用修改）
│   ├── types.rs         # 題目用到的型態（部分章節有）
│   ├── exercises.rs     # 練習題（學生作答處）
│   └── solution.rs      # 參考解答
└── tests/exercises.rs   # 自動測試
```

## 怎麼使用

**方法一：Colab（不用安裝任何東西）**
點上表的「Open In Colab」，先「在雲端硬碟中儲存複本」，執行第一格安裝 Rust，之後就能直接修改、執行範例與練習。

**方法二：自己的電腦**

```bash
# 先到 https://rustup.rs 安裝 Rust
git clone https://github.com/ccwu0918/rust-programming.git
cd rust-programming

cargo run -p ch04-ownership --example borrows     # 執行範例
cargo test -p ch04-ownership                      # 檢查練習（還沒寫完會顯示 FAILED）
cargo test --workspace --features solution        # 用參考解答跑全部測試
```

練習題中尚未完成的地方寫著 `todo!()`，執行到時會 panic，所以測試會失敗；把它換成正確的程式碼後測試就會通過。加上 `--features solution` 時，`lib.rs` 會改用 `solution.rs` 的參考解答。

建議搭配 VS Code 與 rust-analyzer 擴充套件，可以即時看到型態與編譯錯誤。

## 給教師：搭配 GitHub Classroom

1. 以本專案為範本建立作業範本前，先刪除參考解答：`find . -name solution.rs -delete`，並把各章 `src/lib.rs` 中 `feature = "solution"` 的四行一併刪除。
2. 自動評分指令使用 `cargo test -p chXX-主題`。
3. Colab 筆記本是由 `python3 tools/gen_notebooks.py` 根據各章 README 與程式碼產生的，修改教材後重新執行即可同步。

## 回報問題與參與改進

發現錯字、程式跑不動或說明不清楚，歡迎到 [Issues](https://github.com/ccwu0918/rust-programming/issues) 回報，或 fork 後送 Pull Request。送 PR 前請先確認：

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --features solution -- -D warnings
cargo test --workspace --features solution
```

## 授權

本專案全部內容（講義、範例、練習題、測試與筆記本）以 [MIT License](LICENSE) 釋出，© 2026 吳佳駿。
