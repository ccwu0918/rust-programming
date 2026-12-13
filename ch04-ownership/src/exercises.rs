// 第 4 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch04-ownership
#![allow(unused_variables)]

/// 交換 `*a` 與 `*b` 的值。
/// 提示：可以用暫存變數，也可以查查 `std::mem::swap`。
pub fn swap(a: &mut i32, b: &mut i32) {
    todo!()
}

/// 把 `*v` 加上 `offset`。
pub fn calibrate(v: &mut f64, offset: f64) {
    todo!()
}

/// 把切片裡的每一個值都加上 `offset`，直接修改，不回傳。
/// 提示：`for x in values.iter_mut() { *x += ... }`。
pub fn calibrate_all(values: &mut [f64], offset: f64) {
    todo!()
}

/// 回傳指向 `a`、`b` 中較大值的借用（相等時回傳 `a`）。
/// 注意：回傳的是參數本身的借用，不是新的值。
pub fn larger<'a>(a: &'a f64, b: &'a f64) -> &'a f64 {
    todo!()
}

/// 接收 `label` 的所有權，在後面加上 `" ("`、`unit`、`")"` 後回傳。
/// 例如 `append_label(String::from("電壓"), "V") == "電壓 (V)"`。
/// 提示：`label` 已經是你的了，可以宣告成 `mut label` 直接 `push_str`，不必複製。
pub fn append_label(label: String, unit: &str) -> String {
    todo!()
}
