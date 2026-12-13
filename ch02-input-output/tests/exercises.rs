use ch02_input_output::*;

#[test]
fn format_reading_works() {
    assert_eq!(format_reading("電壓", 3.3, "V"), "電壓: 3.30 V");
    assert_eq!(format_reading("電流", 0.0125, "A"), "電流: 0.01 A");
    assert_eq!(format_reading("溫度", -40.0, "°C"), "溫度: -40.00 °C");
}

#[test]
fn parse_vr_ok() {
    assert_eq!(parse_vr("12 470"), Ok((12.0, 470.0)));
    assert_eq!(parse_vr("  3.3   1e3 \n"), Ok((3.3, 1000.0)));
}

#[test]
fn parse_vr_errors() {
    for bad in ["12", "abc 1", "", "5 0", "5 -10", "1 2 3"] {
        assert!(parse_vr(bad).is_err(), "parse_vr({bad:?}) 應該回傳 Err");
    }
}
