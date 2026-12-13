use ch10_errors_files::*;

fn recs() -> Vec<Record> {
    vec![
        Record {
            second: 0,
            volt: 12.0,
            amp: 1.5,
        },
        Record {
            second: 1,
            volt: 11.95,
            amp: 1.52,
        },
        Record {
            second: 2,
            volt: 12.1,
            amp: 1.55,
        },
    ]
}

#[test]
fn write_log_format() {
    let mut buf = Vec::new();
    write_log(&mut buf, &recs()[..2]).expect("寫入記憶體不應該失敗");
    let text = String::from_utf8(buf).unwrap();
    assert_eq!(text, "second,volt,amp\n0,12.000,1.500\n1,11.950,1.520\n");
}

#[test]
fn round_trip() {
    let mut buf = Vec::new();
    write_log(&mut buf, &recs()).unwrap();
    let back = read_log(buf.as_slice()).expect("讀回不應該失敗");
    assert_eq!(back, recs());
}

#[test]
fn header_only() {
    let back = read_log("second,volt,amp\n".as_bytes()).expect("只有表頭應該回傳 Ok");
    assert!(back.is_empty());
}

#[test]
fn format_errors() {
    for (input, line) in [
        ("second,volt,amp\n0,abc,1.5\n", 2),
        ("second,volt,amp\n0,12,1\nx,12,1.5\n", 3),
        ("second,volt,amp\n0,12\n", 2),
    ] {
        match read_log(input.as_bytes()) {
            Err(LogError::Format { line: got, .. }) => {
                assert_eq!(got, line, "輸入 {input:?} 的錯誤行號")
            }
            other => panic!("輸入 {input:?} 應該回傳 LogError::Format，實際 {other:?}"),
        }
    }
}

#[test]
fn range_error() {
    let input = "second,volt,amp\n0,12.000,1.0\n1,45.000,1.0\n";
    match read_log(input.as_bytes()) {
        Err(LogError::Range { line, volt }) => {
            assert_eq!(line, 3);
            assert_eq!(volt, 45.0);
        }
        other => panic!("電壓 45 V 應該回傳 LogError::Range，實際 {other:?}"),
    }
}
