// 第 8 章練習用的型態定義，不要修改。

/// 馬達控制指令。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    /// 啟動
    Start,
    /// 停止
    Stop,
    /// 設定轉速
    SetRpm(u32),
    /// 查詢狀態
    Status,
}
