use ch08_enums_matching::*;

#[test]
fn parse_command_valid() {
    assert_eq!(parse_command("start"), Some(Command::Start));
    assert_eq!(parse_command("  stop \n"), Some(Command::Stop));
    assert_eq!(parse_command("status"), Some(Command::Status));
    assert_eq!(parse_command("set 1500"), Some(Command::SetRpm(1500)));
    assert_eq!(parse_command("set   0"), Some(Command::SetRpm(0)));
}

#[test]
fn parse_command_invalid() {
    for bad in [
        "set",
        "set abc",
        "set 1 2",
        "set -5",
        "fly",
        "",
        "start now",
        "START",
    ] {
        assert_eq!(
            parse_command(bad),
            None,
            "parse_command({bad:?}) 應該是 None"
        );
    }
}

#[test]
fn describe_works() {
    assert_eq!(describe(Command::Start), "啟動");
    assert_eq!(describe(Command::Stop), "停止");
    assert_eq!(describe(Command::SetRpm(1500)), "設定轉速 1500");
    assert_eq!(describe(Command::Status), "查詢狀態");
}

#[test]
fn average_valid_works() {
    assert_eq!(average_valid(&[Some(1.0), None, Some(3.0)]), Some(2.0));
    assert_eq!(average_valid(&[Some(4.5)]), Some(4.5));
    assert_eq!(average_valid(&[None, None]), None);
    assert_eq!(average_valid(&[]), None);
}
