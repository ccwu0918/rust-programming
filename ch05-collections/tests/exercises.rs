use ch05_collections::*;
use std::collections::HashMap;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn stats_works() {
    let (avg, vpp, rms) = stats(&[1.0, -1.0, 1.0, -1.0]);
    assert!(
        near(avg, 0.0) && near(vpp, 2.0) && near(rms, 1.0),
        "stats([1,-1,1,-1]) = ({avg}, {vpp}, {rms})"
    );

    let (avg, vpp, rms) = stats(&[3.0, 4.0]);
    assert!(
        near(avg, 3.5) && near(vpp, 1.0) && near(rms, 12.5_f64.sqrt()),
        "stats([3,4]) = ({avg}, {vpp}, {rms})"
    );

    assert_eq!(stats(&[]), (0.0, 0.0, 0.0));
}

#[test]
fn peak_hour_works() {
    let mut kwh = [0.0; 24];
    kwh[7] = 1.5;
    kwh[19] = 2.8;
    kwh[20] = 2.8;
    assert_eq!(peak_hour(&kwh), 19, "同為最大時應該取最早的時段");
    assert_eq!(peak_hour(&[0.0; 24]), 0);
}

#[test]
fn count_parts_works() {
    let want: HashMap<String, usize> = [("R", 2), ("C", 1), ("LED", 1)]
        .map(|(k, v)| (k.to_string(), v))
        .into();
    assert_eq!(count_parts("R1, R2,C1 , LED1"), want);

    let want: HashMap<String, usize> = [("U", 3), ("J", 1)].map(|(k, v)| (k.to_string(), v)).into();
    assert_eq!(count_parts("U1,U2,U10,J1"), want);

    assert!(count_parts("").is_empty());
}
