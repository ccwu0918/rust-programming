# 第 5 章：陣列、Vec、字串與 HashMap

> 本章目標：用 Rust 的集合型態取代 C 陣列和 C++ STL，並學會用迭代器（iterator）寫出簡潔又安全的迴圈。

## 陣列：大小固定

```c
double kwh[24];                    // C：內容是垃圾值
int n = sizeof(kwh) / sizeof(kwh[0]);
```

```rust
let kwh = [0.0_f64; 24];           // Rust：一定要初始化，型態是 [f64; 24]
let n = kwh.len();
```

| | C／C++ | Rust |
|---|---|---|
| 越界存取 | 未定義行為 | 常數索引**編譯錯誤**；執行期越界 **panic** 並指出哪一行 |
| 安全存取 | 自己檢查 | `kwh.get(30)` 回傳 `Option`，越界是 `None` |
| 傳進函式 | 退化成指標，長度遺失 | 通常借用成切片 `&[f64]`，長度跟著走 |

## Vec：可以長大的陣列（≈ `std::vector`）

| C++ `vector` | Rust `Vec` |
|---|---|
| `vector<double> v;` | `let mut v: Vec<f64> = Vec::new();` |
| `vector<double> v = {1.2, 3.4};` | `let v = vec![1.2, 3.4];` |
| `vector<double> v(n, 0.0);` | `let v = vec![0.0; n];` |
| `v.push_back(x);` | `v.push(x);` |
| `v.pop_back();` | `v.pop()`（回傳 `Option`，空的時候是 `None`） |
| `v.size()` | `v.len()` |
| `for (auto x : v)` | `for x in &v` |
| `for (auto &x : v) x *= 2;` | `for x in &mut v { *x *= 2.0; }` |

## 迭代器：Rust 的招牌寫法

很多 C 裡要寫 `for (int i = 0; ...)` 的迴圈，Rust 習慣用迭代器串起來：

```rust
let samples = vec![1.2, 3.4, 2.2, 5.0];

let sum: f64 = samples.iter().sum();
let max = samples.iter().cloned().fold(f64::MIN, f64::max);
let above: Vec<f64> = samples.iter().filter(|&&x| x > 2.0).cloned().collect();
let squared: Vec<f64> = samples.iter().map(|x| x * x).collect();
for (i, x) in samples.iter().enumerate() { /* i 是索引 */ }
```

| 方法 | 作用 |
|---|---|
| `iter()`、`iter_mut()`、`into_iter()` | 唯讀借用、可變借用、取得所有權地走訪 |
| `map`、`filter`、`enumerate`、`zip`、`rev`、`take`、`skip` | 轉換、篩選、加索引、配對、反向、取前幾個、跳過 |
| `sum`、`count`、`min_by`、`max_by`、`fold`、`any`、`all` | 彙總 |
| `collect()` | 把結果收集成 `Vec`、`String`、`HashMap`…… |

迭代器編譯後跟手寫迴圈一樣快（零成本抽象），而且不會有索引越界的問題。

## 字串：`String` 與 `&str`

| | 擁有資料？ | 可修改？ | 類比 |
|---|---|---|---|
| `String` | ✅ 在 heap 上 | ✅（要 `mut`） | `std::string` |
| `&str` | ❌ 借用別人的 | ❌ | `const char*`＋長度、`std::string_view` |

```rust
let literal: &str = "R1=4.7kΩ";           // 字串常值是 &str
let mut owned = String::from("R1");      // 建立自己的 String
owned.push_str("=4.7kΩ");
let view: &str = &owned;                 // String 可以借用成 &str
```

函式參數用 `&str`，就能同時接受 `String` 和字串常值。

⚠️ Rust 字串是 UTF-8，**不能用整數索引**取字元（`s[0]` 是編譯錯誤），因為一個中文字佔 3 個位元組：

```rust
let s = "電阻";
s.len();                 // 6：位元組數
s.chars().count();       // 2：字元數
s.chars().nth(1);        // Some('阻')
```

| C | Rust |
|---|---|
| `strlen(s)` | `s.len()`（位元組）或 `s.chars().count()`（字元） |
| `strcmp(a, b) == 0` | `a == b` |
| `strcat` | `s.push_str(t)` 或 `format!("{a}{b}")` |
| `strtok(s, ",")` | `s.split(',')` |
| `strstr(s, "R")` | `s.contains("R")`、`s.find("R")` |
| `atof(s)` | `s.parse::<f64>()` |

## HashMap 與 BTreeMap

```rust
use std::collections::HashMap;

let mut stock: HashMap<String, u32> = HashMap::new();
*stock.entry("R".to_string()).or_insert(0) += 1;   // 不存在就先放 0，再加 1
if let Some(qty) = stock.get("C") { println!("{qty}"); }
```

`HashMap` 的走訪順序不固定；需要依鍵排序時改用 `BTreeMap`（≈ C++ 的 `std::map`）。

💡 **比喻**：陣列像焊死在板子上的 24 顆記憶體晶片，`Vec` 像可以插拔擴充的記憶體插槽，切片 `&[T]` 像示波器框出的一段觀察視窗 —— 只是「看」那一段，資料本身只有一份。

範例：

- [examples/kwh.rs](examples/kwh.rs)：一天 24 小時用電量（陣列、迭代器）
- [examples/signal.rs](examples/signal.rs)：取樣訊號的平均、峰對峰值、RMS（Vec、迭代器）
- [examples/bom.rs](examples/bom.rs)：解析 BOM 表的元件標記（字串、BTreeMap）

## 🔍 找錯誤

```rust
let names = vec![String::from("VCC"), String::from("GND")];
for n in names {
    println!("{n}");
}
println!("共 {} 個", names.len());
```

<details><summary>✅ 解答</summary>

`for n in names` 會呼叫 `into_iter()`，把 `names` 的所有權**移進**迴圈，迴圈結束後 `names` 就不能再用了（`borrow of moved value`）。只想讀取時要寫 `for n in &names`。
</details>

## 📝 練習

完成 [src/exercises.rs](src/exercises.rs)：

- `stats`：計算取樣值的平均、峰對峰值與有效值
- `peak_hour`：找出 24 小時中用電最多的時段
- `count_parts`：統計 BOM 字串中各類元件的數量

```bash
cargo test -p ch05-collections
```
