# 第 7 章：struct 與 impl — Rust 的「類別」

> 本章目標：Rust 沒有 `class`。學會用 `struct`＋`impl` 區塊＋模組可見性，做到 C++ 類別的封裝、建構子與成員函式。

## 從 C++ class 到 Rust struct

```cpp
class Motor {
private:
    int rpm, maxRPM;
public:
    Motor(int max) : rpm(0), maxRPM(max) {}
    bool setRPM(int r) { if (r < 0 || r > maxRPM) return false; rpm = r; return true; }
    int getRPM() const { return rpm; }
};
```

```rust
pub struct Motor {
    rpm: u32,                   // 沒有 pub：模組外看不到（≈ private）
    max_rpm: u32,
}

impl Motor {
    pub fn new(max_rpm: u32) -> Self {          // 慣例：new 當建構子
        Motor { rpm: 0, max_rpm }
    }

    pub fn set_rpm(&mut self, r: u32) -> Result<(), String> {   // &mut self：會修改自己
        if r > self.max_rpm {
            return Err(format!("轉速 {r} 超過上限 {}", self.max_rpm));
        }
        self.rpm = r;
        Ok(())
    }

    pub fn rpm(&self) -> u32 { self.rpm }       // &self：唯讀；getter 不加 get_
}
```

| C++ | Rust |
|---|---|
| `class` | `struct` 存資料，`impl` 區塊放方法 |
| `private:`／`public:` | 欄位和方法預設**私有**，加 `pub` 才公開 |
| 存取控制的單位是 class | 存取控制的單位是**模組**（同一個模組裡都看得到私有欄位） |
| `this->rpm` | `self.rpm` |
| `const` 成員函式 | `&self` |
| 一般成員函式 | `&mut self` |
| 會「吃掉」物件的函式 | `self`（取得所有權，例如 `into_xxx`、`build`） |
| 建構子 `Motor(int)` | 關聯函式 `Motor::new(...)`（沒有 `self` 參數，用 `::` 呼叫） |
| 解構子 `~Motor()` | 實作 `Drop` trait（第 6 章） |
| `static int count;` | 模組層級的 `static`（需要 `AtomicUsize` 之類才能安全修改） |
| `operator<<` | 實作 `Display` trait，就能用 `{}` 印出 |
| 拷貝建構子 | `#[derive(Clone)]`，明確呼叫 `.clone()` |

## derive：讓編譯器自動實作常用功能

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub volt: f64,
    pub amp: f64,
}
```

| derive | 得到的功能 |
|---|---|
| `Debug` | 可以用 `{:?}` 印出 |
| `Clone` | 可以 `.clone()` |
| `Copy` | 指定時自動複製（欄位都是 Copy 型態才行） |
| `PartialEq` | 可以用 `==` 比較 |
| `Default` | `Reading::default()` 建立全部是零值的物件 |

## 建立 struct

```rust
let r = Reading { volt: 3.3, amp: 0.02 };
let r2 = Reading { amp: 0.05, ..r };          // 其他欄位沿用 r
let Reading { volt, amp } = r;                // 解構
```

💡 **比喻**：struct 的私有欄位就像馬達驅動器的內部暫存器，`pub` 方法是面板上的旋鈕。使用者只能轉旋鈕（而且旋鈕有限位），不能打開機殼直接改暫存器。

範例：[src/motor.rs](src/motor.rs) 定義一個馬達控制器模組，[examples/motorctl.rs](examples/motorctl.rs) 從 crate **外部**使用它，所以只看得到 `pub` 的東西。

```bash
cargo run -p ch07-structs-impl --example motorctl
```

## 🔍 找錯誤：碰不到的欄位

在 `examples/motorctl.rs` 裡加上這行：

```rust
let mut m = Motor::new("主軸", 3000);
m.rpm = 99999;
```

<details><summary>✅ 解答</summary>

編譯錯誤：`field rpm of struct Motor is private`。`rpm` 沒有 `pub`，只有 `motor` 模組自己看得到。要改轉速必須呼叫 `m.set_rpm(...)`，而 `set_rpm` 會檢查範圍 —— 這就是封裝。
</details>

## 📝 練習

[src/types.rs](src/types.rs) 已經定義好 `Motor` 的欄位，請在 [src/exercises.rs](src/exercises.rs) 完成它的方法：

- `new`、`start`、`stop`、`is_running`、`set_rpm`、`rpm`
- 實作 `Display`，讓 `format!("{motor}")` 印出 `主軸: 1500/3000 rpm`

```bash
cargo test -p ch07-structs-impl
```
