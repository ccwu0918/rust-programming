// 第 10 章參考解答

use crate::{LogError, Record, MAX_VOLT};
use std::io::{self, BufRead, Write};

/// 把紀錄以 CSV 格式寫到 w。
pub fn write_log<W: Write>(w: &mut W, recs: &[Record]) -> io::Result<()> {
    writeln!(w, "second,volt,amp")?;
    for r in recs {
        writeln!(w, "{},{:.3},{:.3}", r.second, r.volt, r.amp)?;
    }
    Ok(())
}

/// 讀回 CSV 紀錄。
pub fn read_log<R: BufRead>(r: R) -> Result<Vec<Record>, LogError> {
    let mut recs = Vec::new();
    for (i, line) in r.lines().enumerate().skip(1) {
        let line = line?;
        let no = i + 1;
        let fmt_err = |msg: String| LogError::Format { line: no, msg };
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 3 {
            return Err(fmt_err(format!("需要 3 個欄位，實際 {} 個", fields.len())));
        }
        let second: u32 = fields[0]
            .trim()
            .parse()
            .map_err(|e| fmt_err(format!("秒數：{e}")))?;
        let volt: f64 = fields[1]
            .trim()
            .parse()
            .map_err(|e| fmt_err(format!("電壓：{e}")))?;
        let amp: f64 = fields[2]
            .trim()
            .parse()
            .map_err(|e| fmt_err(format!("電流：{e}")))?;
        if !(0.0..=MAX_VOLT).contains(&volt) {
            return Err(LogError::Range { line: no, volt });
        }
        recs.push(Record { second, volt, amp });
    }
    Ok(recs)
}
