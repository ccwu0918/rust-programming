// 第 1 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch01-types-operators
#![allow(unused_variables)]

/// 用歐姆定律計算電流 I = V / R（單位：安培）。
pub fn current(v: f64, r: f64) -> f64 {
    todo!()
}

/// 把暫存器 `reg` 的第 `n` 個位元設為 1，回傳新的值。
/// 例如 `set_bit(0b0000_0001, 3) == 0b0000_1001`。
pub fn set_bit(reg: u8, n: u32) -> u8 {
    todo!()
}

/// 把暫存器 `reg` 的第 `n` 個位元清為 0，回傳新的值。
/// 提示：Rust 的位元反相是 `!`。
pub fn clear_bit(reg: u8, n: u32) -> u8 {
    todo!()
}

/// 回傳暫存器 `reg` 的第 `n` 個位元是否為 1。
pub fn test_bit(reg: u8, n: u32) -> bool {
    todo!()
}

/// 回傳多個 `u8` 的平均值（無條件捨去）。空切片回傳 0。
/// 例如 `average_u8(&[250, 250, 250]) == 250`。
/// 注意：用 `u8` 直接加總會溢位，先轉成較大的型態（例如 `u32`）再加。
pub fn average_u8(values: &[u8]) -> u8 {
    todo!()
}
