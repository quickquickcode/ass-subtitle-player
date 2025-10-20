use std::sync::mpsc;

use arboard::Clipboard;
use eframe::egui::{self, Context, Layout, RichText, Sense};

use crate::{parser::parse_ass, model::{FavoritesStore, Subtitle, TokenKind}, player::Player, storage::{Storage, Settings}};
use crate::textcodec::decode_to_string;
use crate::fonts::install_cjk_fonts;

pub struct AppState {
    storage: Storage,
    settings: Settings,
    favorites: FavoritesStore,
    player: Player,
    clipboard: Option<Clipboard>,
    // background parsing
    rx: mpsc::Receiver<Result<Subtitle, String>>,
    tx: mpsc::Sender<String>,
    open_error: Option<String>,
    show_fav_panel: bool,
}

impl AppState {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Install CJK fonts for proper Chinese rendering
        install_cjk_fonts(&cc.egui_ctx);
        let storage = Storage::new();
        let settings = storage.load_settings();
        let favorites = storage.load_favorites();
    let player = Player::with_speed(settings.speed.max(0.1).min(4.0));
        let clipboard = Clipboard::new().ok();
        let (tx, rx_s) = mpsc::channel();
        let (tx_s, rx) = mpsc::channel();
        // small bridge thread: get paths and parse
        std::thread::spawn(move || {
            while let Ok(path) = rx_s.recv() {
                let res = std::fs::read(&path)
                    .map_err(|e| format!("读取文件失败: {}", e))
                    .and_then(|bytes| {
                        let (text, _enc) = decode_to_string(&bytes);
                        parse_ass(&text).map_err(|e| format!("解析失败: {}", e))
                    });
                let _ = tx_s.send(res);
            }
        });
        Self {
            storage,
            settings,
            favorites,
            player,
            clipboard,
            rx,
            tx,
            open_error: None,
            show_fav_panel: true,
        }
    }

    pub fn open_file(&mut self, path: String) {
        self.open_error = None;
        let _ = self.tx.send(path.clone());
        // recent files
        if !self.settings.recent_files.contains(&path) {
            self.settings.recent_files.insert(0, path);
            if self.settings.recent_files.len() > 10 {
                self.settings.recent_files.pop();
            }
        }
        let _ = self.storage.save_settings(&self.settings);
    }
}

impl eframe::App for AppState {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // receive parsed result
        while let Ok(res) = self.rx.try_recv() {
            match res {
                Ok(sub) => {
                    self.player.load(sub);
                    self.player.set_speed(self.settings.speed);
                }
                Err(e) => { self.open_error = Some(e); }
            }
        }

        self.player.tick();

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("打开字幕...").clicked() {
                    if let Some(file) = rfd::FileDialog::new().add_filter("ASS", &["ass"]).pick_file() {
                        if let Some(p) = file.to_str() { self.open_file(p.to_string()); }
                    }
                }
                if ui.button(if self.player.is_playing { "暂停" } else { "播放" }).clicked() {
                    if self.player.is_playing { self.player.pause(); } else { self.player.play(); }
                }
                if ui.button("⏮ -1s").clicked() { self.player.seek(self.player.position_ms.saturating_sub(1000)); }
                if ui.button("+1s ⏭").clicked() { self.player.seek(self.player.position_ms.saturating_add(1000).min(self.player.duration_ms)); }
                ui.label(format!("时间: {:02}:{:02}.{:03} / {:02}:{:02}.{:03}",
                    self.player.position_ms/60000, (self.player.position_ms/1000)%60, self.player.position_ms%1000,
                    self.player.duration_ms/60000, (self.player.duration_ms/1000)%60, self.player.duration_ms%1000));
                ui.separator();
                ui.label("倍速");
                for sp in [0.5, 1.0, 1.5, 2.0] { if ui.button(format!("{sp}x")).clicked() { self.player.set_speed(sp as f32); self.settings.speed = sp as f32; let _ = self.storage.save_settings(&self.settings);} }
                ui.separator();
                if ui.button(if self.show_fav_panel {"隐藏收藏"} else {"显示收藏"}).clicked() { self.show_fav_panel = !self.show_fav_panel; }
            });
        });

        if self.show_fav_panel {
            egui::SidePanel::right("fav").resizable(true).show(ctx, |ui| {
                ui.heading("收藏单词");
                ui.separator();
                let mut items: Vec<_> = self.favorites.items.values().collect();
                items.sort_by_key(|f| std::cmp::Reverse(f.count));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for f in items {
                        ui.horizontal(|ui| { ui.label(RichText::new(&f.word).strong()); ui.label(format!("x{}", f.count)); });
                    }
                });
                ui.separator();
                if ui.button("导出 JSON").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("favorites.json").save_file() {
                        let _ = std::fs::write(path, serde_json::to_string_pretty(&self.favorites).unwrap_or_default());
                    }
                }
                if ui.button("清空收藏").clicked() { self.favorites.items.clear(); let _ = self.storage.save_favorites(&self.favorites); }
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // drag & drop
            if !ui.input(|i| i.raw.dropped_files.is_empty()) {
                ui.input(|i| {
                    for f in &i.raw.dropped_files {
                        if let Some(path) = &f.path { if let Some(s) = path.to_str() { self.open_file(s.to_string()); } }
                    }
                });
            }

            if let Some(err) = &self.open_error {
                ui.colored_label(egui::Color32::RED, format!("错误: {err}"));
            }

            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                // progress bar
                let position = self.player.position_ms as f32;
                let duration = (self.player.duration_ms.max(1)) as f32;
                let mut t = position / duration;
                if ui.add(egui::Slider::new(&mut t, 0.0..=1.0).text("进度")).changed() {
                    let new_pos = (t * duration) as u32; self.player.seek(new_pos);
                }
                ui.add_space(10.0);
            });

            // Render active dialogues
            let actives = self.player.active_dialogues();
            let mut any = false;
            for d in actives {
                any = true;
                for line in &d.text_lines {
                    ui.horizontal_wrapped(|ui| {
                        for token in line {
                            match token.kind {
                                TokenKind::Word => {
                                    let resp = ui.add(egui::Label::new(RichText::new(&token.text).size(20.0)).sense(Sense::click()));
                                    if resp.clicked() {
                                        if let Some(cb) = self.clipboard.as_mut() { let _ = cb.set_text(token.text.clone()); }
                                    }
                                    resp.context_menu(|ui| {
                                        if ui.button("收藏单词").clicked() {
                                            self.favorites.add(&token.text);
                                            let _ = self.storage.save_favorites(&self.favorites);
                                            ui.close_menu();
                                        }
                                    });
                                }
                                _ => { ui.label(RichText::new(&token.text).size(20.0)); }
                            }
                        }
                    });
                }
                ui.add_space(8.0);
            }
            if !any {
                ui.with_layout(Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                    ui.label(RichText::new("拖拽 .ass 文件到此处，或点击上方“打开字幕”按钮").italics());
                });
            }
        });

        ctx.request_repaint();
    }
}
