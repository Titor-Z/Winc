//! 输入的测试：浮层的焦点和快捷键、右键菜单、输入法接管的按键。

use super::*;

pub(super) mod menus;

#[test]
fn notices_stack_up_from_the_bottom_right_above_the_status_bar() {
    let mut app = blank_app(false);
    app.notify(NoticeKind::Info, "第一条");
    app.notify(NoticeKind::Warning, "第二条");
    paint(&mut app);
    assert_eq!(app.hits.notices.len(), 2);
    let margin = 8.0;
    let (newer, older) = (&app.hits.notices[0], &app.hits.notices[1]);
    // 最新的提示贴在窗口右下角，底边在状态栏上方留出间距。
    assert!((newer.card.bottom() - (app.layout.status.y - margin)).abs() < 0.5);
    assert!((newer.card.right() - (app.layout.window.right() - margin)).abs() < 0.5);
    // 旧提示堆在它上方，两条之间留同样的间距。
    assert!((older.card.bottom() - (newer.card.y - margin)).abs() < 0.5);
}

#[test]
fn notice_history_opens_at_the_bottom_right_above_the_status_bar() {
    let mut app = blank_app(false);
    app.notify(NoticeKind::Info, "第一条");
    app.open_notice_history();
    paint(&mut app);
    let picker = app.layout.picker;
    let margin = 8.0;
    assert!((picker.right() - (app.layout.window.right() - margin)).abs() < 0.5);
    assert!((picker.bottom() - (app.layout.status.y - margin)).abs() < 0.5);
}

#[test]
fn losing_focus_cancels_a_pressed_confirmation_button() {
    let mut app = blank_app(false);
    app.show_confirm("删除文件", "", "删除", |_| None);
    paint(&mut app);
    let button = app.overlays.alert.as_ref().unwrap().parts.buttons[0];
    let point = (button.x + 4.0, button.y + 4.0);
    app.on_mouse_move(point.0, point.1);
    app.on_mouse_down(MouseButton::Left);
    app.focus_changed(false);
    app.focus_changed(true);
    app.on_mouse_up(MouseButton::Left);
    assert!(app.overlays.alert.is_some());
    click(&mut app, point);
    assert!(app.overlays.alert.is_none());
}
