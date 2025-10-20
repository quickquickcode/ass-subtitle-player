/// ASS字幕播放器的主入口函数
/// 
/// 该函数初始化并启动一个基于eframe的GUI应用程序。
/// 
/// # 模块说明
/// - `parser`: 字幕解析模块
/// - `model`: 数据模型模块
/// - `player`: 播放器核心模块
/// - `storage`: 存储管理模块
/// - `ui`: 用户界面模块
/// - `textcodec`: 文本编码解码模块
/// - `fonts`: 字体处理模块
/// 
/// # 返回值
/// 返回 `eframe::Result<()>`，表示应用程序的运行结果
/// 
/// # 示例
/// ```no_run
/// fn main() -> eframe::Result<()> {
///     // 应用程序将在此处启动
/// }
/// ```
mod parser;
mod model;
mod player;
mod storage;
mod ui;
mod textcodec;
mod fonts;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "ASS Subtitle Player",
        native_options,
        // 创建应用程序状态的闭包
        Box::new(|cc| Box::new(ui::AppState::new(cc))),
    )
}
