//! 串聯 RLC 電路分析器：命令列參數、運算子多載、頻率掃描與 CSV 輸出。
//!
//! cargo run -p ch11-project-rlc --example analyzer -- -r 10 -l 0.01 -c 1e-6 --csv sweep.csv

use ch11_project_rlc::rlc::{Circuit, Point};
use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};

struct Options {
    r: f64,
    l: f64,
    c: f64,
    v: f64,
    points: usize,
    csv: Option<String>,
}

/// 簡單的命令列解析（實務上會用 clap 套件）
fn parse_args() -> Result<Options, String> {
    let mut o = Options {
        r: 10.0,
        l: 10e-3,
        c: 1e-6,
        v: 10.0,
        points: 41,
        csv: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(format!("{flag} 後面缺少數值"))?;
        let num = || {
            value
                .parse::<f64>()
                .map_err(|e| format!("{flag} 的數值 {value:?} 錯誤：{e}"))
        };
        match flag.as_str() {
            "-r" => o.r = num()?,
            "-l" => o.l = num()?,
            "-c" => o.c = num()?,
            "-v" => o.v = num()?,
            "-n" => o.points = value.parse().map_err(|e| format!("-n：{e}"))?,
            "--csv" => o.csv = Some(value),
            _ => return Err(format!("不認識的參數 {flag}（可用：-r -l -c -v -n --csv）")),
        }
    }
    Ok(o)
}

fn save_csv(path: &str, pts: &[Point]) -> std::io::Result<()> {
    let mut w = BufWriter::new(File::create(path)?);
    writeln!(w, "freq_hz,z_ohm,i_amp,phase_deg")?;
    for p in pts {
        writeln!(
            w,
            "{:.3},{:.4},{:.6},{:.2}",
            p.freq, p.z_mag, p.i_mag, p.phase_deg
        )?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let opt = parse_args()?;
    let circuit = Circuit::new(opt.r, opt.l, opt.c)?;

    let f0 = circuit.resonant_freq();
    let q = circuit.q_factor();
    println!(
        "電路：R={} Ω  L={} H  C={} F  電源 {} V",
        opt.r, opt.l, opt.c, opt.v
    );
    println!(
        "諧振頻率 f0 = {f0:.1} Hz，Q = {q:.2}，頻寬 = {:.1} Hz",
        f0 / q
    );
    println!(
        "諧振時阻抗 Z = {:.2} Ω，電流 = {:.3} A\n",
        circuit.impedance(f0),
        circuit.current(opt.v, f0).abs()
    );

    let pts = circuit.sweep(opt.v, f0 / 10.0, f0 * 10.0, opt.points);
    let peak = pts.iter().map(|p| p.i_mag).fold(0.0, f64::max);

    println!(
        "{:>10} {:>10} {:>9} {:>8}  電流響應",
        "f(Hz)", "|Z|(ohm)", "|I|(A)", "phase"
    );
    for p in pts.iter().step_by(2) {
        let bar = "█".repeat((p.i_mag / peak * 40.0) as usize);
        println!(
            "{:>10.1} {:>10.2} {:>9.4} {:>8.1}  {bar}",
            p.freq, p.z_mag, p.i_mag, p.phase_deg
        );
    }

    if let Some(path) = &opt.csv {
        save_csv(path, &pts)?;
        println!("\n已輸出 {} 點到 {path}", pts.len());
    }
    Ok(())
}
