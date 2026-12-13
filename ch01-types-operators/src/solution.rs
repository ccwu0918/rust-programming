// 第 1 章參考解答

/// 歐姆定律 I = V / R。
pub fn current(v: f64, r: f64) -> f64 {
    v / r
}

/// 把第 n 個位元設為 1。
pub fn set_bit(reg: u8, n: u32) -> u8 {
    reg | (1 << n)
}

/// 把第 n 個位元清為 0。
pub fn clear_bit(reg: u8, n: u32) -> u8 {
    reg & !(1 << n)
}

/// 回傳第 n 個位元是否為 1。
pub fn test_bit(reg: u8, n: u32) -> bool {
    reg & (1 << n) != 0
}

/// 多個 u8 的平均值，先轉成 u32 加總避免溢位。
pub fn average_u8(values: &[u8]) -> u8 {
    if values.is_empty() {
        return 0;
    }
    let sum: u32 = values.iter().map(|&v| v as u32).sum();
    (sum / values.len() as u32) as u8
}
