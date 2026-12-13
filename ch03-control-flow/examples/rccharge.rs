//! RC 電路充電模擬：while 迴圈，以及可以帶值離開的 loop。
//!
//! 電容電壓 Vc(t) = Vs·(1 − e^(−t/RC))，這裡用小步長數值模擬。
//!
//! cargo run -p ch03-control-flow --example rccharge

fn main() {
    const VS: f64 = 5.0; // 電源電壓 V
    const R: f64 = 10e3; // 10 kΩ
    const C: f64 = 100e-6; // 100 µF
    const DT: f64 = 1e-3; // 每步 1 ms
    let tau = R * C; // 時間常數 1 s

    let mut vc = 0.0;
    let mut t = 0.0;
    let mut next_report = 0.0;

    while vc < 0.99 * VS {
        let i = (VS - vc) / R; // 充電電流
        vc += i / C * DT; // dV = I/C · dt
        t += DT;
        if t >= next_report {
            println!("t = {:.1} τ\tVc = {vc:.3} V", t / tau);
            next_report += tau / 2.0;
        }
    }
    println!("充到 99% 共花 {t:.2} 秒（約 {:.1} τ）", t / tau);

    // loop 可以用 break 帶值離開（取代 do-while 加旗標變數）
    let mut attempt = 0;
    let passed_at = loop {
        attempt += 1;
        println!("開機自我檢測，第 {attempt} 次");
        if attempt == 3 {
            break attempt;
        }
    };
    println!("第 {passed_at} 次檢測通過");
}
