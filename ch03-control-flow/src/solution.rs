// 第 3 章參考解答

/// 依單顆鋰電池電壓回傳狀態。
pub fn battery_level(v: f64) -> &'static str {
    match v {
        x if x >= 4.0 => "滿電",
        x if x >= 3.7 => "正常",
        x if x >= 3.4 => "偏低",
        _ => "請充電",
    }
}

/// 電阻色碼顏色轉成數字。
pub fn color_digit(color: &str) -> Option<u32> {
    let d = match color {
        "黑" => 0,
        "棕" => 1,
        "紅" => 2,
        "橙" => 3,
        "黃" => 4,
        "綠" => 5,
        "藍" => 6,
        "紫" => 7,
        "灰" => 8,
        "白" => 9,
        _ => return None,
    };
    Some(d)
}

/// 判斷閏年。
#[allow(clippy::manual_is_multiple_of)] // 教學用：保留和 C 相同的 % 寫法
pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// 達到 percent% 所需的最少整數個時間常數。
pub fn time_constants_to(percent: f64) -> u32 {
    let mut n = 1;
    while (1.0 - (-(n as f64)).exp()) * 100.0 < percent {
        n += 1;
    }
    n
}
