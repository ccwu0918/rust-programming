//! 資料記錄器：寫 CSV 檔、讀回分析，示範 ?、自訂錯誤型態與 Write trait。
//!
//! cargo run -p ch10-errors-files --example datalogger

use std::error::Error;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;

#[derive(Debug, Clone, Copy)]
struct Record {
    second: u32,
    volt: f64,
    amp: f64,
}

#[derive(Debug)]
enum LogError {
    Io(io::Error),
    Format { line: usize, msg: String },
}

impl fmt::Display for LogError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LogError::Io(e) => write!(f, "檔案錯誤：{e}"),
            LogError::Format { line, msg } => write!(f, "第 {line} 行格式錯誤：{msg}"),
        }
    }
}

impl Error for LogError {}

impl From<io::Error> for LogError {
    fn from(e: io::Error) -> Self {
        LogError::Io(e)
    }
}

/// 寫到任何實作 Write 的地方：檔案、螢幕或記憶體
fn write_csv<W: Write>(w: &mut W, recs: &[Record]) -> io::Result<()> {
    writeln!(w, "second,volt,amp")?;
    for r in recs {
        writeln!(w, "{},{:.3},{:.3}", r.second, r.volt, r.amp)?;
    }
    Ok(())
}

fn read_csv(path: &Path) -> Result<Vec<Record>, LogError> {
    let file = File::open(path)?; // io::Error 透過 From 自動轉成 LogError::Io
    let mut recs = Vec::new();
    for (i, line) in BufReader::new(file).lines().enumerate().skip(1) {
        let line = line?;
        let fields: Vec<&str> = line.split(',').collect();
        let bad = |msg: String| LogError::Format { line: i + 1, msg };
        if fields.len() != 3 {
            return Err(bad(format!("需要 3 個欄位，實際 {} 個", fields.len())));
        }
        let second = fields[0].parse().map_err(|e| bad(format!("秒數 {e}")))?;
        let volt = fields[1].parse().map_err(|e| bad(format!("電壓 {e}")))?;
        let amp = fields[2].parse().map_err(|e| bad(format!("電流 {e}")))?;
        recs.push(Record { second, volt, amp });
    }
    Ok(recs)
}

// main 也可以回傳 Result：出錯時會印出錯誤並以非 0 結束碼離開
fn main() -> Result<(), Box<dyn Error>> {
    let recs: Vec<Record> = (0..10)
        .map(|s| Record {
            second: s,
            volt: 12.0 + 0.2 * (s as f64).sin(),
            amp: 1.0 + 0.05 * s as f64,
        })
        .collect();

    let dir = std::env::temp_dir().join("rust-datalogger");
    fs::create_dir_all(&dir)?;
    let path = dir.join("log.csv");

    {
        // BufWriter 先寫進緩衝區；離開這個區塊時 Drop 會自動 flush 並關檔
        let mut w = BufWriter::new(File::create(&path)?);
        write_csv(&mut w, &recs)?;
    }

    println!("── CSV 內容（前 3 筆，直接寫到螢幕）──");
    write_csv(&mut io::stdout(), &recs[..3])?;

    let back = read_csv(&path)?;
    let energy: f64 = back.iter().map(|r| r.volt * r.amp).sum(); // 每筆 1 秒
    println!(
        "讀回 {} 筆，平均功率 {:.2} W，總能量 {energy:.1} J",
        back.len(),
        energy / back.len() as f64
    );

    // 錯誤處理示範：用 match 區分不同錯誤
    let broken = dir.join("broken.csv");
    fs::write(&broken, "second,volt,amp\n0,12.0,1.0\n1,abc,1.0\n")?;
    for p in [dir.join("missing.csv"), broken] {
        match read_csv(&p) {
            Ok(r) => println!("讀到 {} 筆", r.len()),
            Err(LogError::Io(e)) if e.kind() == io::ErrorKind::NotFound => {
                println!("{} 不存在", p.display())
            }
            Err(e) => println!("{e}"),
        }
    }

    fs::remove_dir_all(&dir)?;
    Ok(())
}
