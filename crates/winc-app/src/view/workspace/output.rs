//! 输出面板：按频道显示的只追加文本流，频道由停靠顶栏的下拉选择器切换。
//!
//! 日志格式的行已带时间戳、级别与消息，纯文本格式原样显示；每行等宽绘制，超出面板宽度的部分
//! 截断。

use super::*;
use crate::app::workspace::output::OUTPUT_ROW;

/// 绘制输出面板；面板没有显示时不绘制。
pub(in crate::view) fn draw_output(app: &mut App, frame: &mut Frame<'_>) {
    if !app.output_shown() {
        return;
    }
    let list = app.output_list_rect();
    if list.w <= 0.0 || list.h <= 0.0 {
        return;
    }
    let palette = std::sync::Arc::clone(&app.palette);
    let p = &*palette;
    let max_scroll = app.output_max_scroll();
    if app.panels.output.follow {
        app.panels.output.scroll = max_scroll;
    }
    let scroll = app.panels.output.scroll.clamp(0.0, max_scroll);
    app.panels.output.scroll = scroll;
    let size = app.fonts.ui_small;
    let lines: Vec<String> = app
        .panels
        .output
        .current_channel()
        .map(|channel| channel.lines.iter().map(|line| line.text()).collect())
        .unwrap_or_default();
    if lines.is_empty() {
        let empty = t!("workspace-output-empty");
        draw_empty_state(app, frame, (list, list), &empty, None);
        return;
    }
    let offset = drawn_scroll(scroll);
    let mut y = list.y - offset;
    for line in &lines {
        let row = Rect::new(list.x, y, list.w, OUTPUT_ROW);
        y += OUTPUT_ROW;
        if row.bottom() <= list.y || row.y >= list.bottom() {
            continue;
        }
        let text = ellipsize(frame, line, size, (row.w - 16.0).max(0.0));
        mono_label(frame, app, size, (row.x + 10.0, row), &text, p.text, list);
    }
}
