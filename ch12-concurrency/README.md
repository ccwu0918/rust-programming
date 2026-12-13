# 第 12 章（進階）：無懼並行 — 執行緒、channel 與 Arc&lt;Mutex&gt;

> 本章目標：體驗 Rust 最自豪的特色「無懼並行」（fearless concurrency）—— 資料競爭在 Rust 裡是**編譯錯誤**，不是半夜才出現的隨機 bug。

## 從 pthread 到 std::thread

```c
#include <pthread.h>
void *worker(void *arg) { ... }
pthread_t t;
pthread_create(&t, NULL, worker, &data);   // data 被兩個執行緒共用，安全嗎？編譯器不管
pthread_join(t, NULL);
```

```rust
use std::thread;

let handle = thread::spawn(move || {       // move：把用到的變數所有權搬進執行緒
    expensive_work()
});
let result = handle.join().unwrap();       // 等待結束並取得回傳值
```

## 為什麼 Rust 的並行比較安全？

回想第 4 章的借用規則：**同一時間只能有一個可變借用**。這條規則在多執行緒時一樣成立，所以下面這段程式根本無法編譯：

```rust
let mut count = 0;
let handles: Vec<_> = (0..10).map(|_| {
    thread::spawn(|| { count += 1; })      // ❌ 編譯錯誤：執行緒可能活得比 count 久，而且多個執行緒會同時修改它
}).collect();
```

在 C 裡同樣的程式碼可以編譯，執行結果卻每次都不一樣。Rust 用兩個 trait 在編譯時檢查：

| trait | 意義 |
|---|---|
| `Send` | 這個值可以**移動**到另一個執行緒 |
| `Sync` | 這個值可以被多個執行緒**同時借用** |

大部分型態會自動實作這兩個 trait；`Rc`、原始指標這類不安全的型態則不會，用錯就編譯失敗。

## 三種常見做法

| 需求 | Rust 的工具 | C／C++ 對照 |
|---|---|---|
| 每個執行緒處理自己的資料，最後收集結果 | `thread::scope` | `pthread_create` + `pthread_join` |
| 執行緒之間傳遞訊息 | `std::sync::mpsc::channel` | 自己寫 queue + mutex + condition variable |
| 多個執行緒共用、修改同一份資料 | `Arc<Mutex<T>>` | `shared_ptr` + `std::mutex` |

### thread::scope：可以借用區域變數的執行緒

```rust
let data = vec![1.0, 2.0, 3.0];
let results = thread::scope(|s| {
    let h1 = s.spawn(|| rms(&data[..2]));   // 直接借用 data，不用 move
    let h2 = s.spawn(|| rms(&data[2..]));
    (h1.join().unwrap(), h2.join().unwrap())
});                                          // scope 結束前保證所有執行緒都已結束
```

### channel：多個生產者、一個消費者

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel();
for ch in 0..4 {
    let tx = tx.clone();                    // 每個生產者一份傳送端
    thread::spawn(move || tx.send(sample(ch)).unwrap());
}
drop(tx);                                   // 關閉原本的傳送端
for v in rx { /* 所有傳送端都關閉後迴圈結束 */ }
```

### Arc&lt;Mutex&lt;T&gt;&gt;：共享可變狀態

```rust
use std::sync::{Arc, Mutex};

let count = Arc::new(Mutex::new(0));        // Arc：多執行緒的參考計數指標
let c = Arc::clone(&count);
thread::spawn(move || {
    *c.lock().unwrap() += 1;                // lock() 回傳的守衛離開作用域時自動解鎖
});
```

C 的 mutex 是「旁邊放一把鎖，大家約定好要先上鎖再碰資料」，忘了上鎖編譯器也不知道。Rust 的 `Mutex<T>` 把資料**包在鎖裡面**，不上鎖根本拿不到資料。

💡 **比喻**：C 的共享記憶體像一間沒有門鎖的實驗室，大家口頭約定輪流使用；Rust 的 `Mutex` 像有門禁卡的實驗室，沒刷卡門根本打不開，用完離開時門自動上鎖。

範例：

- [examples/adc.rs](examples/adc.rs)：4 個 ADC 通道同時取樣（`thread::scope`）
- [examples/pipeline.rs](examples/pipeline.rs)：取樣 → 濾波 → 告警 三段管線（channel、逾時）
- [examples/counter.rs](examples/counter.rs)：多執行緒計數器（`Arc<Mutex>`、`AtomicU64`）

## 🔍 找錯誤：為什麼這段無法編譯？

```rust
use std::rc::Rc;
use std::thread;

let shared = Rc::new(vec![1, 2, 3]);
let s = Rc::clone(&shared);
thread::spawn(move || println!("{:?}", s));
```

<details><summary>✅ 解答</summary>

`Rc` 的參考計數不是原子操作，兩個執行緒同時增減計數會出錯，所以 `Rc` 沒有實作 `Send`，編譯錯誤：`Rc<Vec<i32>> cannot be sent between threads safely`。改用 `Arc`（Atomic Reference Counted）即可。在 C++ 裡，把非執行緒安全的物件傳給另一個執行緒，編譯器完全不會阻止你。
</details>

## 📝 練習

完成 [src/exercises.rs](src/exercises.rs)：

- `parallel_rms`：每個通道一個執行緒計算 RMS，結果依通道順序回傳
- `sum_channel`：從 channel 收資料直到所有傳送端關閉，回傳總和
- `count_parallel`：多個執行緒共同累加一個計數器

```bash
cargo test -p ch12-concurrency
```
