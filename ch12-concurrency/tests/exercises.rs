use ch12_concurrency::*;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn parallel_rms_works() {
    let channels = vec![
        vec![1.0, -1.0, 1.0, -1.0],
        vec![3.0, 4.0],
        vec![],
        vec![2.0, 2.0, 2.0],
    ];
    let want = [1.0, 12.5_f64.sqrt(), 0.0, 2.0];
    let got = parallel_rms(&channels);
    assert_eq!(got.len(), want.len());
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!((g - w).abs() < 1e-9, "通道 {i} 的 RMS = {g}，應該是 {w}");
    }
    assert!(parallel_rms(&[]).is_empty());
}

#[test]
fn sum_channel_works() {
    let (tx, rx) = mpsc::channel();
    for chunk in [[1.5, 2.5], [3.0, 0.0]] {
        let tx = tx.clone();
        thread::spawn(move || {
            for v in chunk {
                tx.send(v).unwrap();
                thread::sleep(Duration::from_millis(1));
            }
        });
    }
    drop(tx); // 關閉原本的傳送端，否則接收端永遠等不到結束

    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || done_tx.send(sum_channel(rx)).unwrap());
    let got = done_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("sum_channel 超過 5 秒沒有回傳，是不是沒有在傳送端關閉時結束？");
    assert_eq!(got, 7.0);
}

#[test]
fn count_parallel_works() {
    assert_eq!(count_parallel(8, 10_000), 80_000);
    assert_eq!(count_parallel(1, 5), 5);
    assert_eq!(count_parallel(0, 100), 0);
}
