// 第 4 章參考解答

/// 交換兩個值。
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

/// 把 *v 加上 offset。
pub fn calibrate(v: &mut f64, offset: f64) {
    *v += offset;
}

/// 把切片裡的每一個值都加上 offset。
pub fn calibrate_all(values: &mut [f64], offset: f64) {
    for x in values.iter_mut() {
        *x += offset;
    }
}

/// 回傳指向較大值的借用。
pub fn larger<'a>(a: &'a f64, b: &'a f64) -> &'a f64 {
    if b > a {
        b
    } else {
        a
    }
}

/// 接收所有權，加上單位後回傳。
pub fn append_label(mut label: String, unit: &str) -> String {
    label.push_str(" (");
    label.push_str(unit);
    label.push(')');
    label
}
