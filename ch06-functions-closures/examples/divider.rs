//! 分壓電路：用 Result 取代 C 的「錯誤碼＋輸出指標參數」，用 tuple 回傳多個值。
//!
//! cargo run -p ch06-functions-closures --example divider

/// 回傳分壓輸出 Vout = Vin · R2 / (R1 + R2)。
fn divider(vin: f64, r1: f64, r2: f64) -> Result<f64, String> {
    if r1 < 0.0 || r2 < 0.0 {
        return Err("電阻不能是負的".to_string());
    }
    if r1 + r2 == 0.0 {
        return Err("電阻總和不能是 0".to_string());
    }
    Ok(vin * r2 / (r1 + r2))
}

/// 用 tuple 一次回傳兩個值
fn current_and_power(v: f64, r: f64) -> (f64, f64) {
    let i = v / r;
    (i, v * i)
}

/// ? 運算子：解析失敗就把錯誤往上丟
fn parse_divider(line: &str) -> Result<f64, String> {
    let nums: Vec<f64> = line
        .split_whitespace()
        .map(|s| s.parse::<f64>().map_err(|e| format!("{s:?} 不是數字：{e}")))
        .collect::<Result<_, _>>()?; // 任何一個失敗，整個就是 Err
    if nums.len() != 3 {
        return Err(format!("需要 3 個數字，實際 {} 個", nums.len()));
    }
    divider(nums[0], nums[1], nums[2])
}

fn main() {
    for (vin, r1, r2) in [
        (5.0, 10e3, 10e3),
        (12.0, 9.1e3, 3.3e3),
        (3.3, 0.0, 0.0),
        (5.0, -1.0, 100.0),
    ] {
        match divider(vin, r1, r2) {
            Ok(v) => println!("Vin={vin} R1={r1} R2={r2} → Vout = {v:.3} V"),
            Err(e) => println!("Vin={vin} R1={r1} R2={r2} → 錯誤：{e}"),
        }
    }

    let (i, p) = current_and_power(12.0, 470.0);
    println!("12 V 接 470 Ω：I = {:.2} mA，P = {p:.3} W", i * 1000.0);

    for line in ["5 1000 1000", "5 1k 1000", "5 1000"] {
        println!("parse_divider({line:?}) = {:?}", parse_divider(line));
    }
}
