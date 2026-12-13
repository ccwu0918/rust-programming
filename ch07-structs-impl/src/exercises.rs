// 第 7 章練習：把 todo!() 換成你的程式碼，然後執行 cargo test -p ch07-structs-impl
#![allow(unused_variables)]

use crate::Motor;
use std::fmt;

impl Motor {
    /// 建立一台名為 `name`、最高轉速 `max_rpm` 的馬達，初始為停止、轉速 0。
    pub fn new(name: &str, max_rpm: u32) -> Self {
        todo!()
    }

    /// 啟動馬達。
    pub fn start(&mut self) {
        todo!()
    }

    /// 停止馬達，並把轉速歸零。
    pub fn stop(&mut self) {
        todo!()
    }

    /// 回傳馬達是否運轉中。
    pub fn is_running(&self) -> bool {
        todo!()
    }

    /// 設定轉速。下列情況回傳 `Err`，而且不改變轉速：
    /// - 馬達尚未啟動
    /// - `r > max_rpm`
    pub fn set_rpm(&mut self, r: u32) -> Result<(), String> {
        todo!()
    }

    /// 回傳目前轉速。
    pub fn rpm(&self) -> u32 {
        todo!()
    }
}

impl fmt::Display for Motor {
    /// 印出 `<name>: <rpm>/<max_rpm> rpm`，例如 `主軸: 1500/3000 rpm`。
    /// 提示：`write!(f, "...", ...)`，用法和 `format!` 一樣。
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}
