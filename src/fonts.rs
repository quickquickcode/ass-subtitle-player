use std::path::PathBuf;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

pub fn install_cjk_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    if let Some(bytes) = find_cjk_font_bytes() {
        fonts.font_data.insert("cjk".to_owned(), FontData::from_owned(bytes));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "cjk".to_owned());
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "cjk".to_owned());
        ctx.set_fonts(fonts);
    }
}

fn find_cjk_font_bytes() -> Option<Vec<u8>> {
    // Windows fonts folder
    let win_dir = std::env::var("WINDIR").ok().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("C:/Windows"));
    let fonts_dir = win_dir.join("Fonts");
    let candidates = [
        // Prefer TTF/OTF (TTC support is spotty in ttf-parser)
        "simhei.ttf", // 黑体
        "simkai.ttf", // 楷体
        "Deng.ttf",   // 等线
        "msyh.ttf",   // 微软雅黑（可能是 ttc，更换下一个）
        "Microsoft YaHei UI.ttf",
        "SourceHanSansCN-Normal.otf",
        "NotoSansCJKsc-Regular.otf",
    ];

    for name in candidates {
        let p = fonts_dir.join(name);
        if p.exists() {
            if let Ok(bytes) = std::fs::read(&p) { return Some(bytes); }
        }
    }
    None
}
