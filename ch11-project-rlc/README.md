# 第 11 章：綜合專題 — 串聯 RLC 電路分析器

> 本章目標：把前面學到的 struct、trait、運算子多載、Result、迭代器與檔案輸出串起來，完成一個可以實際用來分析電路的命令列工具。

## 題目

串聯 RLC 電路接上振幅 V、頻率 f 的弦波電源：

```
   ┌──R──L──C──┐
   │           │
  (~) V, f     │
   └───────────┘
```

| 物理量 | 公式 |
|---|---|
| 角頻率 | ω = 2πf |
| 總阻抗 | Z = R + j(ωL − 1/(ωC)) |
| 電流 | I = V / Z（複數，含相位） |
| 諧振頻率 | f₀ = 1 / (2π√(LC)) |
| 品質因數 | Q = (1/R)·√(L/C) |
| 頻寬 | BW = f₀ / Q |

## 運算子多載：自己做一個複數型態

Rust 標準函式庫沒有複數型態（實務上會用 `num-complex` 套件），正好拿來練習運算子多載。C++ 寫 `operator+`，Rust 實作 `std::ops::Add` trait：

```cpp
Complex operator+(const Complex& a, const Complex& b) {   // C++
    return {a.re + b.re, a.im + b.im};
}
```

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex { pub re: f64, pub im: f64 }

impl Add for Complex {                                     // Rust
    type Output = Complex;
    fn add(self, rhs: Complex) -> Complex {
        Complex { re: self.re + rhs.re, im: self.im + rhs.im }
    }
}

let z = z1 + z2;     // 實作 Add 之後就能用 +
```

| 運算子 | trait | 運算子 | trait |
|---|---|---|---|
| `a + b` | `Add` | `-a` | `Neg` |
| `a - b` | `Sub` | `a += b` | `AddAssign` |
| `a * b` | `Mul` | `a == b` | `PartialEq` |
| `a / b` | `Div` | `a < b` | `PartialOrd` |

和 C++ 不同的是：Rust **不能**多載 `=`、`&&`、`||`，也不能自創新的運算子，避免程式碼變得難以閱讀。

複數除法公式：(a + bj) / (c + dj) = [(ac + bd) + (bc − ad)j] / (c² + d²)

## 程式架構

```
ch11-project-rlc/
├── src/rlc.rs          # 完整的電路模型模組（範例程式使用）
├── examples/analyzer.rs # 命令列工具：分析、頻率掃描、輸出 CSV
└── src/exercises.rs    # 練習：自己實作複數運算與電路計算
```

```bash
cargo run -p ch11-project-rlc --example analyzer
cargo run -p ch11-project-rlc --example analyzer -- -r 10 -l 0.01 -c 1e-6 --csv sweep.csv
```

`cargo run` 後面的 `--` 表示「之後的參數交給程式，不是給 Cargo」。命令列參數用 `std::env::args()` 讀取；實務上會用 `clap` 套件。

## 加分題

1. 把 `sweep.csv` 用 Python（matplotlib）或試算表畫成頻率響應圖，觀察 R 變大時諧振峰怎麼變化。
2. 加入 `--parallel` 參數，改成分析並聯 RLC。
3. 改用 `num-complex` 套件取代自己寫的 `Complex`（在 `Cargo.toml` 加一行相依套件）。
4. 用第 12 章的執行緒同時掃描好幾組 R 值。

## 📝 練習

[src/types.rs](src/types.rs) 定義了 `Complex`、`Circuit`、`Point`。請在 [src/exercises.rs](src/exercises.rs) 完成：

- `Complex` 的 `Add`、`Sub`、`Mul`、`Div` 與 `abs`、`arg`
- `Circuit::new`（檢查元件值）、`impedance`、`resonant_freq`、`q_factor`、`current`、`sweep`

```bash
cargo test -p ch11-project-rlc
```
