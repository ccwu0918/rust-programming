//! 馬達控制器：示範 struct、impl、私有欄位與 Display。

use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 建立過幾台馬達（相當於 C++ 的 static 成員；多執行緒安全的計數器）
static COUNT: AtomicUsize = AtomicUsize::new(0);

/// 馬達控制器。欄位全部私有，外部只能透過方法操作。
#[derive(Debug)]
pub struct Motor {
    name: String,
    rpm: u32,
    max_rpm: u32,
    running: bool,
}

impl Motor {
    /// 建立一台馬達（關聯函式，用 `Motor::new` 呼叫）
    pub fn new(name: &str, max_rpm: u32) -> Self {
        COUNT.fetch_add(1, Ordering::Relaxed);
        Motor {
            name: name.to_string(),
            rpm: 0,
            max_rpm,
            running: false,
        }
    }

    /// 目前建立過幾台馬達
    pub fn count() -> usize {
        COUNT.load(Ordering::Relaxed)
    }

    pub fn start(&mut self) {
        self.running = true;
    }

    pub fn stop(&mut self) {
        self.running = false;
        self.rpm = 0;
    }

    /// 設定轉速；未啟動或超出範圍時回傳錯誤，轉速不變
    pub fn set_rpm(&mut self, r: u32) -> Result<(), String> {
        if !self.running {
            return Err(format!("{} 尚未啟動", self.name));
        }
        if r > self.max_rpm {
            return Err(format!("{} 轉速 {r} 超過上限 {}", self.name, self.max_rpm));
        }
        self.rpm = r;
        Ok(())
    }

    pub fn rpm(&self) -> u32 {
        self.rpm
    }
}

/// 實作 Display 之後就能用 {} 印出（相當於 C++ 多載 operator<<）
impl fmt::Display for Motor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let state = if self.running { "運轉中" } else { "停止" };
        write!(
            f,
            "[{}] {state} {}/{} rpm",
            self.name, self.rpm, self.max_rpm
        )
    }
}
