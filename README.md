# ASS Subtitle Player (Rust + egui)

一个可将 .ass 字幕拖入窗口并按时间播放显示的轻量应用：
- 拖拽/打开 ASS 文件
- 播放/暂停/Seek/倍速
- 当前台词中的英文单词可点击复制；右键收藏，并在侧栏查看/导出

## 构建

需要 Rust 工具链（nightly 非必需）：https://rustup.rs/

```powershell
# 进入项目目录
cd .\ass-subtitle-player
# 构建发布版本（Windows 单 exe）
cargo build --release
# 运行调试
cargo run
```

生成的可执行文件位于 `target\release\ass-subtitle-player.exe`。

## 备注

- 解析 ASS 仅覆盖 [Events] -> Format/Dialogue 的常见字段，复杂样式/特效暂不支持。
- 若文件编码不是 UTF-8，可能需要手动转换为 UTF-8（后续可自动探测）。
