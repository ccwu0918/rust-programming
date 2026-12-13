// 第 7 章參考解答

use crate::Motor;
use std::fmt;

impl Motor {
    /// 建立一台馬達。
    pub fn new(name: &str, max_rpm: u32) -> Self {
        Motor {
            name: name.to_string(),
            rpm: 0,
            max_rpm,
            running: false,
        }
    }

    /// 啟動馬達。
    pub fn start(&mut self) {
        self.running = true;
    }

    /// 停止馬達並把轉速歸零。
    pub fn stop(&mut self) {
        self.running = false;
        self.rpm = 0;
    }

    /// 是否運轉中。
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// 設定轉速。
    pub fn set_rpm(&mut self, r: u32) -> Result<(), String> {
        if !self.running {
            return Err("馬達尚未啟動".to_string());
        }
        if r > self.max_rpm {
            return Err(format!("轉速 {r} 超過上限 {}", self.max_rpm));
        }
        self.rpm = r;
        Ok(())
    }

    /// 目前轉速。
    pub fn rpm(&self) -> u32 {
        self.rpm
    }
}

impl fmt::Display for Motor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}/{} rpm", self.name, self.rpm, self.max_rpm)
    }
}
