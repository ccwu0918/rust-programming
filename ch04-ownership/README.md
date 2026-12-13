# 第 4 章：所有權與借用 — Rust 的核心

> 本章目標：理解 Rust 最獨特的設計 —— 所有權（ownership）、移動（move）、借用（borrow）與生命週期（lifetime）。這一章是學會 Rust 的關鍵，請放慢速度讀。

## 先回想 C 的記憶體問題

```c
char *s = malloc(16);
strcpy(s, "hello");
char *t = s;          // 兩個指標指向同一塊記憶體
free(s);
printf("%s", t);      // use-after-free：未定義行為
free(t);              // double free：可能當機或被攻擊
```

這兩種錯誤 C 編譯器完全不會警告。Rust 用三條規則在**編譯時**就把它們擋掉。

## 所有權三規則

1. 每個值都有一個**擁有者**（owner）變數。
2. 同一時間只能有**一個**擁有者。
3. 擁有者離開作用域（scope）時，值會自動被釋放（相當於自動呼叫 `free`）。

```rust
{
    let s = String::from("hello");   // s 擁有這個字串（記憶體在 heap 上）
    println!("{s}");
}                                     // s 離開作用域，記憶體自動釋放 —— 不用 free
```

這就是 C++ 的 RAII，但 Rust **強制**每個值都這樣管理。

## 移動（move）

```rust
let s = String::from("hello");
let t = s;                // 所有權「移動」給 t，s 從此不能再用
println!("{s}");          // ❌ 編譯錯誤：borrow of moved value: `s`
```

C 的 `t = s` 是複製指標，兩個變數指向同一塊記憶體，之後誰負責 free 就說不清了。Rust 的 `let t = s` 是**把責任交出去**，同一時間只有一個人負責釋放，所以不可能 double free。

傳給函式也一樣會移動：

```rust
fn consume(s: String) { /* s 在這裡被釋放 */ }

let name = String::from("ADC0");
consume(name);
println!("{name}");       // ❌ name 已經被移走了
```

### 什麼時候不是移動而是複製？

`i32`、`f64`、`bool`、`char` 這些小型、存在 stack 上的型態實作了 `Copy`，指定時直接複製，原本的變數仍然能用。要明確複製 `String`、`Vec` 這種在 heap 上的資料，用 `.clone()`。

| 型態 | `let b = a;` 之後 `a` 還能用嗎？ |
|---|---|
| `i32`、`f64`、`bool`、`char`、只含這些的 tuple／陣列 | ✅ 可以（Copy） |
| `String`、`Vec<T>`、`Box<T>` 等擁有 heap 記憶體的型態 | ❌ 已移動；要保留請用 `a.clone()` |

## 借用（borrow）：使用但不擁有

不想交出所有權，就**借**給別人：

```rust
fn length(s: &String) -> usize {   // &String：借用，不擁有
    s.len()
}

let name = String::from("ADC0");
let n = length(&name);             // 借出去
println!("{name} 長度 {n}");        // ✅ name 還是我的
```

要讓函式修改，就借出**可變借用** `&mut`：

```rust
fn calibrate(v: &mut f64, offset: f64) {
    *v += offset;
}

let mut reading = 3.2;
calibrate(&mut reading, 0.1);      // reading 變成 3.3
```

| C／C++ | Rust | 意義 |
|---|---|---|
| `const double *p`、`const double &r` | `&f64` | 唯讀借用 |
| `double *p`、`double &r` | `&mut f64` | 可修改的借用 |
| `p->field` | `p.field` | 自動解參考 |
| `*p = 3.3` | `*p = 3.3` | 相同 |
| `NULL` | 不存在；可能沒有值請用 `Option<&T>` | |

## 借用規則：最重要的一條

> **同一時間，要嘛有很多個唯讀借用 `&T`，要嘛只有一個可變借用 `&mut T`，兩者不能同時存在。**

```rust
let mut samples = vec![1.0, 2.0, 3.0];
let first = &samples[0];      // 唯讀借用
samples.push(4.0);            // ❌ 編譯錯誤：需要可變借用，但 first 還在用
println!("{first}");
```

為什麼要禁止？因為 `push` 可能讓 `Vec` 重新配置記憶體，`first` 就會指向已經被釋放的舊位置 —— 這正是 C++ 裡 `vector` 迭代器失效的經典 bug。Rust 在編譯時就擋下來了。

💡 **比喻**：圖書館的書可以同時讓很多人在閱覽室翻閱（唯讀借用），但如果有人要在書上做筆記（可變借用），就必須確定其他人都還書了。而書的擁有者（所有權）只有一個，他離開時書就會被回收。

## 生命週期：借用不能比擁有者活得久

```rust
fn dangling() -> &String {
    let s = String::from("hi");
    &s                          // ❌ s 在函式結束時被釋放，回傳的借用會懸空
}
```

C 回傳區域變數的位址是經典 bug，Rust 直接編譯錯誤。正確做法是回傳 `String`（把所有權交出去）。

函式回傳借用時，有時要用**生命週期標註**告訴編譯器「回傳的借用來自哪個參數」：

```rust
fn larger<'a>(a: &'a f64, b: &'a f64) -> &'a f64 {
    if b > a { b } else { a }
}
```

`'a` 讀作「生命週期 a」，意思是：回傳值活得跟 `a`、`b` 中比較短的那個一樣久。大部分情況編譯器會自動推斷，不用寫。

## 切片：借用一部分

```rust
let samples = [1.2, 3.4, 5.6, 7.8];
let window: &[f64] = &samples[1..3];   // 借用第 1～2 個元素，不複製
```

函式參數寫 `&[f64]`，可以同時接受陣列和 `Vec` 的借用，這是最常見的寫法。

範例：

- [examples/moves.rs](examples/moves.rs)：移動、複製與 clone
- [examples/borrows.rs](examples/borrows.rs)：唯讀借用、可變借用與切片

## 🔍 找錯誤：校正值為什麼沒有改變？

```rust
fn calibrate(mut v: f64, offset: f64) {
    v += offset;
}

fn main() {
    let reading = 3.2;
    calibrate(reading, 0.1);
    println!("{reading}");     // 預期 3.3，結果 3.2
}
```

<details><summary>✅ 解答</summary>

`f64` 是 `Copy` 型態，傳進函式時複製了一份，函式改的是複本。要修改呼叫端的變數，參數要寫 `v: &mut f64`，函式裡寫 `*v += offset`，呼叫時寫 `calibrate(&mut reading, 0.1)`，而且 `reading` 要宣告成 `let mut`。

好消息是：Rust 會對這段程式發出 warning（`value assigned to v is never read`），提醒你修改了卻沒用到。
</details>

## 📝 練習

完成 [src/exercises.rs](src/exercises.rs)：

- `swap`：用兩個可變借用交換值
- `calibrate`、`calibrate_all`：透過 `&mut` 修改一個值、一整個切片
- `larger`：回傳指向較大值的借用（需要生命週期標註）
- `append_label`：接收 `String` 的所有權、加上單位後回傳

```bash
cargo test -p ch04-ownership
```
