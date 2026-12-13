// 第 7 章練習用的型態定義，不要修改。

/// 馬達控制器。欄位是 `pub(crate)`：同一個 crate 的程式（你的 exercises.rs）看得到，
/// 外部使用者（tests、其他 crate）看不到。
#[allow(dead_code)] // 練習還沒完成時，欄位尚未被讀取
#[derive(Debug)]
pub struct Motor {
    pub(crate) name: String,
    pub(crate) rpm: u32,
    pub(crate) max_rpm: u32,
    pub(crate) running: bool,
}
