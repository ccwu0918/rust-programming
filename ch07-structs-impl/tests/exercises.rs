use ch07_structs_impl::Motor;

#[test]
fn new_motor_is_stopped() {
    let m = Motor::new("主軸", 3000);
    assert!(!m.is_running());
    assert_eq!(m.rpm(), 0);
}

#[test]
fn start_and_stop() {
    let mut m = Motor::new("風扇", 1200);
    m.start();
    assert!(m.is_running());
    m.set_rpm(800).expect("運轉中設定 800 rpm 不應該出錯");
    m.stop();
    assert!(!m.is_running());
    assert_eq!(m.rpm(), 0, "stop 之後轉速應該歸零");
}

#[test]
fn set_rpm_checks() {
    let mut m = Motor::new("主軸", 3000);
    assert!(m.set_rpm(1000).is_err(), "尚未啟動就設定轉速應該回傳 Err");
    assert_eq!(m.rpm(), 0);
    m.start();
    for r in [0, 1500, 3000] {
        assert!(m.set_rpm(r).is_ok());
        assert_eq!(m.rpm(), r);
    }
    assert!(m.set_rpm(3001).is_err(), "超過上限應該回傳 Err");
    assert_eq!(m.rpm(), 3000, "失敗時轉速不應該改變");
}

#[test]
fn display_format() {
    let mut m = Motor::new("主軸", 3000);
    m.start();
    m.set_rpm(1500).unwrap();
    assert_eq!(format!("{m}"), "主軸: 1500/3000 rpm");
}
