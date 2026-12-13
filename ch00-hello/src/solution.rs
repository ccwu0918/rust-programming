// 第 0 章參考解答（cargo test -p ch00-hello --features solution）

/// 回傳「Hello, <name>!」。
pub fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}
