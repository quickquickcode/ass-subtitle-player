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
        Box::new(|cc| Box::new(ui::AppState::new(cc))),
    )
}
