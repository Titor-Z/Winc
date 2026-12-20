//! 横向终端标签栏的排版与绘制。

use super::*;
use crate::app::AuxTab;

fn over(base: Color, layer: Color) -> Color {
    Color {
        r: base.r + (layer.r - base.r) * layer.a,
        g: base.g + (layer.g - base.g) * layer.a,
        b: base.b + (layer.b - base.b) * layer.a,
        a: base.a + (layer.a - base.a) * layer.a,
    }
}
use crate::app::terminal::strip::{fit_named_tabs, tabs_narrowed};

pub(super) fn draw_header_tabs(
    app: &mut App,
    frame: &mut Frame<'_>,
    area: Rect,
    y: f32,
) -> (f32, Vec<(Rect, HeaderHit)>) {
    draw_horizontal(app, frame, area, y)
}

/// 停靠面板顶部的胶囊标签组：与左侧栏的视图切换使用同一种分段控件样式，图标分辨视图，
/// 不带关闭按钮；当前视图那一段凸起。底部面板最前面固定是「终端」胶囊。
pub(super) fn draw_capsules(
    app: &App,
    frame: &mut Frame<'_>,
    dock: Dock,
    area: Rect,
) -> (Rect, Vec<(Rect, HeaderHit)>) {
    let p = &*app.palette;
    let terminal_rect = app.dock_terminal_tab(dock);
    let views = app.dock_view_tabs(dock);
    let Some(first) = terminal_rect.or_else(|| views.first().map(|(r, _)| *r)) else {
        return (area, Vec::new());
    };
    let last = views.last().map(|(r, _)| *r).unwrap_or(first);
    let clip = Rect::new(area.x, area.y, area.w, area.h);
    let track = Rect::new(
        first.x - 2.0,
        first.y - 2.0,
        (last.right() - first.x + 4.0).min(area.right() - first.x + 2.0),
        first.h + 4.0,
    );
    frame.rect_clipped(track, RADIUS_TAB, p.hover, clip);
    let track_bg = over(p.editor_bg, p.hover);
    let (raised, edge) = workspace::panel::segment_colors(p, track_bg);
    let shown = app.shown_aux_tab_in(dock);
    let terminal_shown = shown.is_none() && terminal_rect.is_some();
    let selected_rect = if terminal_shown {
        terminal_rect
    } else {
        views
            .iter()
            .find(|(_, tab)| Some(*tab) == shown)
            .map(|(r, _)| *r)
    };
    if let Some(slot) = selected_rect {
        frame.rect_clipped(slot, RADIUS_ROW, edge, clip);
        frame.rect_clipped(slot.inset(0.5, 0.5), RADIUS_ROW - 0.5, raised, clip);
    }
    let mut hits = Vec::new();
    if let Some(rect) = terminal_rect {
        let on = terminal_shown;
        let hovered = app.pointer.hover == Hover::TerminalHeader(HeaderHit::Terminal(dock));
        if !on && hovered {
            frame.rect_clipped(rect, RADIUS_ROW, p.hover, clip);
        }
        let color = if hovered { p.text } else { p.text_muted };
        let icon_clip = rect.intersect(clip);
        icons::terminal(frame, center(rect), color, icon_clip);
        hits.push((rect.intersect(area), HeaderHit::Terminal(dock)));
    }
    for (rect, view) in views {
        let on = shown == Some(view);
        let hovered = app.pointer.hover == Hover::TerminalHeader(HeaderHit::AuxTab(view));
        let base = if on {
            raised
        } else if hovered {
            frame.rect_clipped(rect, RADIUS_ROW, p.hover, clip);
            over(track_bg, p.hover)
        } else {
            track_bg
        };
        let color = if hovered { p.text } else { p.text_muted };
        let icon_clip = rect.intersect(clip);
        match view {
            AuxTab::Files => icons::files(frame, center(rect), 0.93, color, icon_clip),
            AuxTab::Search => icons::search(frame, center(rect), 0.93, color, icon_clip),
            AuxTab::Commit => icons::git(frame, center(rect), 0.93, color, icon_clip),
            AuxTab::Outline => icons::list_view(frame, center(rect), color, icon_clip),
            AuxTab::Result(None) => icons::search(frame, center(rect), 0.93, color, icon_clip),
            AuxTab::Result(Some(_)) => icons::bookmark(frame, center(rect), color, icon_clip),
            AuxTab::GitHistory => icons::history(frame, center(rect), color, icon_clip),
            AuxTab::Output => icons::output(frame, center(rect), color, icon_clip),
            AuxTab::Problems => {
                let (errors, _) = app.global_problem_counts();
                let color = if errors > 0 { p.error } else { color };
                icons::warning(frame, center(rect), color, icon_clip);
            }
        }
        if view == AuxTab::Commit && app.commit_count_text().is_some() {
            workspace::panel::draw_change_dot(frame, p, rect, base, icon_clip);
        }
        if view == AuxTab::Problems {
            let total = app.global_problem_total();
            if total > 0 {
                let has_error = app.global_problem_counts().0 > 0;
                draw_problem_badge(app, frame, rect, has_error, total, clip);
            }
        }
        hits.push((rect.intersect(area), HeaderHit::AuxTab(view)));
    }
    let right = last.right() + TAB_GAP;
    (
        Rect::new(right, area.y, (area.right() - right).max(0.0), area.h),
        hits,
    )
}

/// 在问题胶囊右上角绘制问题总数徽标：有错误时为红色，否则为琥珀色。
fn draw_problem_badge(
    app: &App,
    frame: &mut Frame<'_>,
    rect: Rect,
    has_error: bool,
    total: usize,
    clip: Rect,
) {
    let p = &*app.palette;
    let text = if total > 99 {
        "99+".to_owned()
    } else {
        total.to_string()
    };
    let size = app.fonts.ui_small;
    let text_w = frame.measure(Font::ui(size), &text);
    let h = 13.0;
    let w = (text_w + 7.0).max(13.0);
    let x = (rect.right() - w - 1.0).round();
    let y = rect.y - 1.0;
    let pill = Rect::new(x, y, w, h);
    let color = if has_error { p.error } else { p.warning };
    frame.rect_clipped(pill, h / 2.0, color, clip);
    let tx = x + ((w - text_w) / 2.0).max(0.0);
    caps_label(frame, app, size, (tx, pill), &text, p.text_on_accent, clip);
}

/// 辅助标签上的名字。
pub(in crate::view) fn aux_label(tab: AuxTab) -> &'static str {
    match tab {
        AuxTab::Files => ecode_i18n::t!("workspace-sidebar-files"),
        AuxTab::Search => ecode_i18n::t!("workspace-sidebar-search"),
        AuxTab::Commit => ecode_i18n::t!("workspace-sidebar-commit"),
        AuxTab::Outline => ecode_i18n::t!("workspace-outline-title"),
        AuxTab::Result(None) => ecode_i18n::t!("workspace-search-dock-tab"),
        AuxTab::Result(Some(kind)) => kind.title(),
        AuxTab::GitHistory => ecode_i18n::t!("workspace-sidebar-git-history"),
        AuxTab::Problems => ecode_i18n::t!("workspace-problems-title"),
        AuxTab::Output => ecode_i18n::t!("workspace-output-title"),
    }
}

fn draw_horizontal(
    app: &mut App,
    frame: &mut Frame<'_>,
    area: Rect,
    y: f32,
) -> (f32, Vec<(Rect, HeaderHit)>) {
    let p = &*app.palette;
    let (left, room) = (area.x, area.w);
    // 按名字量出每个标签要的宽度，缓冲区在标签栏里复用，不逐帧分配。量字用的字体和绘制名字的
    // 相同，单位都是逻辑像素。
    app.terminal.strip.wanted.clear();
    for tab in &app.terminal.tabs {
        // 正在改名字的标签跟着输入的字变宽。
        let label = match &app.terminal.rename {
            Some((id, field)) if *id == tab.id => field.text(),
            _ => tab.label(),
        };
        let text = frame.measure(Font::ui(app.fonts.ui), label);
        app.terminal.strip.wanted.push(tab_width(text, TAB_TEXT_X));
    }
    let strip = &mut app.terminal.strip;
    fit_named_tabs(&strip.wanted, room, &mut strip.sizes);
    let widths = &app.terminal.strip.sizes;
    // 最窄时仍放不下：标签栏可以横向滚动，切换标签或增减标签时滚到正在看的标签；超出的部分裁剪，
    // 「+」始终显示。还没有标签（刚打开、shell 尚未启动）时不滚动。
    let span = |n: usize| {
        let n = n.min(widths.len());
        widths[..n].iter().sum::<f32>() + TAB_GAP * n.saturating_sub(1) as f32
    };
    let total = span(widths.len());
    let max_scroll = (total - room).max(0.0);
    let active = app.terminal.active;
    let current = app
        .terminal
        .tabs
        .get(active)
        .map(|tab| (tab.id, widths.len(), room));
    let mut scroll = app.terminal.strip.scroll;
    if app.terminal.strip.revealed != current {
        app.terminal.strip.revealed = current;
        let start = (span(active + 1) - widths.get(active).copied().unwrap_or(0.0)).max(0.0);
        scroll = scroll.min(start).max(span(active + 1) - room);
    }
    let scroll = scroll.clamp(0.0, max_scroll);
    app.terminal.strip.scroll = scroll;
    app.terminal.strip.max_scroll = max_scroll;
    app.terminal.strip.start = left - scroll;
    let dragged = app.dragged_terminal_tab();
    let mut rename = app.terminal.rename.take();
    let mut caret = None;
    let strip = &app.terminal.strip;
    let mut hits = Vec::new();
    let mut x = left - scroll;
    let mut lifted = None;
    // 每个位置先绘制在该处关闭的标签（内容淡出后宽度收起），再绘制该处的标签：新建的标签从零宽
    // 展开，内容随后淡入；拖动中的标签最后绘制，位于其他标签之上。
    for slot in 0..=widths.len() {
        for ghost in strip.closing.iter().filter(|g| g.at == slot) {
            let t = ghost.clock.progress();
            let rect = Rect::new(x, y, ghost.size, TAB_H);
            let clip = rect.intersect(area);
            frame.with_opacity(ghost.fade.fade_out(), |frame| {
                let color = if ghost.active { p.text } else { p.text_muted };
                let state = (ghost.active, false);
                draw_tab(
                    app,
                    frame,
                    rect,
                    clip,
                    (&ghost.label, TAB_TEXT_X),
                    state,
                    color,
                );
            });
            x += (ghost.size + TAB_GAP) * (1.0 - t);
        }
        let Some(&w) = widths.get(slot) else {
            break;
        };
        let tab = &app.terminal.tabs[slot];
        let grow = strip.grow(tab.id);
        match dragged {
            Some((id, at)) if id == tab.id => lifted = Some((slot, at)),
            _ => {
                let rect = Rect::new(x + strip.slide(tab.id), y, w, TAB_H);
                let clip = Rect::new(rect.x, y, w * grow, TAB_H).intersect(area);
                frame.with_opacity(reveal(grow), |frame| {
                    let field = rename.as_mut();
                    caret = caret.or(draw_terminal_tab(
                        app, frame, slot, rect, clip, &mut hits, field,
                    ));
                });
            }
        }
        x += (w + TAB_GAP) * grow;
    }
    if let Some((slot, at)) = lifted {
        let rect = Rect::new(at, y, widths[slot], TAB_H);
        let field = rename.as_mut();
        caret = caret.or(draw_terminal_tab(
            app, frame, slot, rect, area, &mut hits, field,
        ));
    }
    app.terminal.rename = rename;
    if caret.is_some() {
        app.ime.cursor = caret;
    }
    // 放不下时被裁掉的一端渐隐，强度随离两端的距离变化，与编辑区标签栏相同。
    let edge = workspace::top_bar::TAB_FADE;
    for (hidden, x, opaque_left) in [
        (scroll, area.x, true),
        (max_scroll - scroll, area.right() - edge, false),
    ] {
        if hidden > 0.0 {
            let rect = Rect::new(x, y, edge, TAB_H);
            frame.with_opacity((hidden / edge).min(1.0), |frame| {
                super::fade(app, frame, rect, p.editor_bg, opaque_left);
            });
        }
    }

    // 标签已经收窄时「+」固定在最右端：新建标签时其他标签立即收窄、新标签从零宽展开，按当前宽度
    // 计算会使「+」先左移，再随动画右移。
    let end = area.right() + TAB_GAP;
    let new_x = if tabs_narrowed(&app.terminal.strip.wanted, widths) {
        end
    } else {
        x.min(end)
    };
    (new_x, hits)
}
