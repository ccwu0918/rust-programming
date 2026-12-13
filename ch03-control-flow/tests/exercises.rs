use ch03_control_flow::*;

#[test]
fn battery_level_works() {
    let cases = [
        (4.2, "滿電"),
        (4.0, "滿電"),
        (3.99, "正常"),
        (3.7, "正常"),
        (3.69, "偏低"),
        (3.4, "偏低"),
        (3.39, "請充電"),
        (2.8, "請充電"),
    ];
    for (v, want) in cases {
        assert_eq!(battery_level(v), want, "battery_level({v})");
    }
}

#[test]
fn color_digit_works() {
    let colors = ["黑", "棕", "紅", "橙", "黃", "綠", "藍", "紫", "灰", "白"];
    for (want, c) in colors.iter().enumerate() {
        assert_eq!(color_digit(c), Some(want as u32), "color_digit({c:?})");
    }
    for c in ["粉", "", "金"] {
        assert_eq!(color_digit(c), None, "不認識的顏色 {c:?} 應該回傳 None");
    }
}

#[test]
fn is_leap_year_works() {
    for (y, want) in [
        (2024, true),
        (2026, false),
        (1900, false),
        (2000, true),
        (2100, false),
    ] {
        assert_eq!(is_leap_year(y), want, "is_leap_year({y})");
    }
}

#[test]
fn time_constants_to_works() {
    let cases = [
        (50.0, 1),
        (63.0, 1),
        (64.0, 2),
        (86.0, 2),
        (95.0, 3),
        (98.0, 4),
        (99.0, 5),
        (99.9, 7),
    ];
    for (p, want) in cases {
        assert_eq!(time_constants_to(p), want, "time_constants_to({p})");
    }
}
