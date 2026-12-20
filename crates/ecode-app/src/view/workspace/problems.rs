//! 全局问题面板：顶部文本筛选框，下方按文件分组列出全部诊断。
//!
//! 每个文件分组显示路径和折叠箭头；诊断行依次是级别图标、消息、来源与编号，最右端是
//! `[行 N, 列 M]`。字段与点击位置由绘制时记录到 `hits.problems`，供悬停、点击和滚动使用。

use ecode_lsp::Severity;

use super::*;
use crate::app::lsp::problem_source_label;
use crate::app::workspace::problems::{PROBLEM_ROW, ProblemsTarget};
use crate::app::{AuxTab, Focus};
use crate::layout::drawn_scroll;

/// 绘制全局问题面板；面板没有显示时不绘制。
pub(in crate::view) fn draw_problems(app: &mut App, frame: &mut Frame<'_>) {
    if !app.problems_shown() {
        return;
    }
    let content = app.dock_content_card(app.view_dock(AuxTab::Problems));
    if content.w <= 0.0 || content.h <= 0.0 {
        return;
    }
    let palette = std::sync::Arc::clone(&app.palette);
    let p = &*palette;
    let mut hits: Vec<(Rect, ProblemsTarget)> = Vec::new();

    // 顶部筛选框：匹配消息、来源与路径。
    let filter_rect = app.problems_filter_rect();
    if filter_rect.w > 0.0 && filter_rect.h > 0.0 {
        let mut filter = std::mem::take(&mut app.panels.problems.filter);
        let placeholder = t!("workspace-problems-filter");
        draw_search_field(
            app,
            frame,
            filter_rect,
            p.editor_bg,
            &mut filter,
            Focus::ProblemsFilter,
            &placeholder,
        );
        app.panels.problems.filter = filter;
        hits.push((filter_rect, ProblemsTarget::Filter));
    }

    let list = app.problems_list_rect();
    let snapshot = app.problems_snapshot();
    let visible = app.panels.problems.visible_groups(&snapshot);
    let mut total_rows = 0usize;
    for (group_index, items) in &visible {
        total_rows += 1;
        let path = &snapshot.groups[*group_index].path;
        if !app.panels.problems.collapsed.contains(path) {
            total_rows += items.len();
        }
    }
    let content_h = total_rows as f32 * PROBLEM_ROW;
    let max_scroll = (content_h - list.h).max(0.0);
    let scroll = app.panels.problems.scroll.clamp(0.0, max_scroll);
    app.panels.problems.scroll = scroll;

    if list.h > 0.0 && list.w > 0.0 {
        if visible.is_empty() {
            let empty = t!("workspace-problems-empty");
            draw_empty_state(app, frame, (list, list), &empty, None);
        } else {
            let offset = drawn_scroll(scroll);
            let mut y = list.y - offset;
            let focused = app.focus == Focus::Problems;
            let size = app.fonts.ui_small;
            for (group_index, items) in &visible {
                let group = &snapshot.groups[*group_index];
                let path = &group.path;
                // 文件分组标题行。
                let row = Rect::new(list.x, y, list.w, PROBLEM_ROW);
                y += PROBLEM_ROW;
                let collapsed = app.panels.problems.collapsed.contains(path);
                if row.bottom() > list.y && row.y < list.bottom() {
                    let clip = list;
                    let pill = Rect::new(
                        row.x + 6.0,
                        row.y + 1.0,
                        (row.w - 12.0).max(0.0),
                        row.h - 2.0,
                    );
                    let target = ProblemsTarget::Group(*group_index);
                    let hovered = app.pointer.hover == Hover::Problems(target);
                    if let Some(color) = row_color(p, false, focused, hovered) {
                        frame.rect_clipped(pill, RADIUS_ROW, color, clip);
                    }
                    let cy = icon_center_y(app, row, size);
                    let turn = if collapsed {
                        0.0
                    } else {
                        std::f32::consts::FRAC_PI_2
                    };
                    icons::chevron_turned(frame, (pill.x + 10.0, cy), 6.0, turn, p.text_dim, clip);
                    let display = ecode_editor::display_path(path, app.editor.root());
                    let name = ellipsize(
                        frame,
                        &display,
                        size,
                        (pill.right() - pill.x - 28.0).max(0.0),
                    );
                    label(
                        frame,
                        app,
                        size,
                        (pill.x + 24.0, row),
                        &name,
                        p.text_muted,
                        clip,
                    );
                    hits.push((row.intersect(list), target));
                }
                if collapsed {
                    continue;
                }
                for &index in items {
                    let Some(item) = group.items.get(index) else {
                        continue;
                    };
                    let row = Rect::new(list.x, y, list.w, PROBLEM_ROW);
                    y += PROBLEM_ROW;
                    if row.bottom() <= list.y || row.y >= list.bottom() {
                        continue;
                    }
                    let clip = list;
                    let pill = Rect::new(
                        row.x + 6.0,
                        row.y + 1.0,
                        (row.w - 12.0).max(0.0),
                        row.h - 2.0,
                    );
                    let target = ProblemsTarget::Item(*group_index, index);
                    let hovered = app.pointer.hover == Hover::Problems(target);
                    let selected = app.panels.problems.selected.as_ref().is_some_and(
                        |(selected_path, selected_index)| {
                            selected_path == path && *selected_index == index
                        },
                    );
                    if let Some(color) = row_color(p, selected, focused, hovered) {
                        frame.rect_clipped(pill, RADIUS_ROW, color, clip);
                    }
                    let cy = icon_center_y(app, row, size);
                    let (color, kind) = severity_look(p, item.display_severity());
                    let icon_x = pill.x + 28.0;
                    match kind {
                        Severity::Error => icons::error(frame, (icon_x, cy), color, clip),
                        Severity::Warning => icons::warning(frame, (icon_x, cy), color, clip),
                        Severity::Information | Severity::Hint => {
                            icons::info(frame, (icon_x, cy), color, clip)
                        }
                    }
                    // 右端依次是位置与来源编号；消息占用余下的宽度。
                    let mut right = pill.right() - 10.0;
                    let location = t!(
                        "workspace-problems-location",
                        line = item.position.line + 1,
                        column = item.position.character + 1
                    );
                    let location_w = frame.measure(Font::ui(size), &location);
                    let location_x = (right - location_w).max(pill.x + 46.0);
                    label(
                        frame,
                        app,
                        size,
                        (location_x, row),
                        &location,
                        p.text_dim,
                        clip,
                    );
                    right = location_x - 10.0;
                    let source = problem_source_label(item.origin.as_deref(), item.code.as_deref());
                    if !source.is_empty() {
                        let source_w = frame.measure(Font::ui(size), &source);
                        let source_x = (right - source_w).max(pill.x + 46.0);
                        let shown =
                            ellipsize(frame, &source, size, (right - pill.x - 46.0).max(0.0));
                        label(
                            frame,
                            app,
                            size,
                            (source_x, row),
                            &shown,
                            p.text_muted,
                            clip,
                        );
                        right = source_x - 10.0;
                    }
                    let message_x = pill.x + 42.0;
                    let room = (right - message_x).max(0.0);
                    let message = ellipsize(frame, &item.message, size, room);
                    label(frame, app, size, (message_x, row), &message, p.text, clip);
                    hits.push((row.intersect(list), target));
                }
            }
            draw_scrollbar(app, frame, ScrollArea::Problems, 0, list, scroll, content_h);
        }
    }
    app.hits.problems = hits;
}

/// 诊断级别对应的图标颜色与图标种类。
fn severity_look(p: &Palette, severity: Severity) -> (Color, Severity) {
    let color = match severity {
        Severity::Error => p.error,
        Severity::Warning => p.warning,
        Severity::Information | Severity::Hint => p.accent,
    };
    (color, severity)
}
