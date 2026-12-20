//! Git 面板的测试：面板模式下日志在编辑区下方的面板中，与编辑区的标签之间整体移动。

use super::*;
use crate::app::git::log::LogTarget;
use crate::app::git::panel::PanelHit;

/// 打开一个有历史的仓库，切到面板模式（测试默认是编辑区模式），按 ⌘9 显示面板。
fn panel_app(name: &str, dark: bool) -> Option<(App, PathBuf)> {
    let dir = search_folder(name);
    let made = use_template(&dir, Template::Panel, |dir| {
        if !build_repo(dir) {
            return false;
        }
        git_in(dir, &["add", "-A"]);
        git_in(dir, &["commit", "-q", "-m", "base"]);
        build_log_history(dir, 6);
        true
    });
    if !made {
        skip_without_git("无法用 git 建测试仓库");
        return None;
    }
    let (mut app, root) = open_git_app(&dir, dark)?;
    app.config.git_log_placement = Some(ecode_config::LogPlacement::Panel);
    app.git.panel.docked = true;
    app.git_refresh();
    app.run_action(Action::GitShowLog);
    paint(&mut app);
    Some((app, root))
}

/// 截图：窗口底部的 Git 面板（`git-panel`、`git-panel-dark`），选中一个提交，打开着一个
/// 文件历史的标签；设置中的「日志位置」（`git-panel-settings`）。
///
/// 运行：`ECODE_SNAPSHOT_DIR=… cargo test -p ecode-app shoot_git_panel -- --ignored`。
#[test]
#[ignore = "截图，手动运行"]
fn shoot_git_panel() {
    for dark in [false, true] {
        let name = if dark { "git-panel-dark" } else { "git-panel" };
        let Some((mut app, root)) = panel_app(name, dark) else {
            return;
        };
        app.open_path(&root.join("src/main.rs"));
        app.git_file_history(&root.join("src/main.rs"));
        app.press_git_panel(PanelHit::Tab(0));
        app.change_log_query(|q| q.branches.clear());
        paint(&mut app);
        app.press_log(LogTarget::Row(2));
        paint(&mut app);
        shoot(&mut app, name);
        if !dark {
            // 设置 → Git 中的「日志位置」。
            app.open_settings();
            app.settings_show_page(crate::layout::SettingsPage::Git);
            app.settle_animations();
            shoot(&mut app, "git-panel-settings");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// 从侧栏分支胶囊打开的分支选择器展开在胶囊下方，滚轮落在选择器上时滚动选择器的列表。
#[test]
fn the_wheel_over_the_sidebar_branch_picker_scrolls_the_picker() {
    use crate::app::scroll::ScrollTarget;

    let Some((mut app, root)) = panel_app("git-panel-picker-wheel", false) else {
        return;
    };
    app.open_branch_picker(crate::app::GitAnchor::Sidebar);
    paint(&mut app);
    let picker = app.layout.picker;
    let branch = app.hits.branch.expect("分支胶囊");
    assert!(picker.y >= branch.bottom(), "选择器应展开在胶囊下方");
    let (x, y) = (picker.x + picker.w / 2.0, picker.y + picker.h / 2.0);
    assert_eq!(app.scroll_target_at(x, y), ScrollTarget::Picker);
    let _ = std::fs::remove_dir_all(&root);
}

/// Git 历史是独立视图，可以放在底部、右侧或左侧；内容始终画在所在区域的卡片里。
#[test]
fn git_history_moves_between_bottom_right_and_left() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let Some((mut app, root)) = panel_app("git-history-view-placement", false) else {
        return;
    };
    let tab = crate::app::AuxTab::GitHistory;
    assert_eq!(app.view_placement(tab), ViewPlacement::Bottom);
    assert_eq!(app.active_bottom_view(), Some(tab));
    let bottom = app.terminal_dock_card(app.bottom_dock());
    assert!(app.layout.git_panel.h > 0.0);
    // Git 历史的操作在顶部面板栏的动态工具栏上，自己的标题栏只剩日志标签。
    use crate::app::terminal::HeaderHit;
    let bar: Vec<_> = app.hits.panel_bar.iter().flatten().copied().collect();
    assert!(
        bar.iter()
            .any(|(_, hit)| *hit == HeaderHit::Git(crate::app::git::panel::PanelHit::Maximize)),
        "动态工具栏应包含最大化：{bar:?}"
    );
    assert!(
        !app.hits
            .git_panel
            .iter()
            .any(|(_, hit)| matches!(hit, crate::app::git::panel::PanelHit::Maximize)),
        "Git 自己的行不应再画操作按钮"
    );
    let bottom_bar = bottom.y + crate::app::terminal::header_height(bottom);
    assert!(
        (app.layout.git_panel.y - bottom_bar).abs() <= 0.5
            && app.layout.git_panel.bottom() <= bottom.bottom() + 0.5,
        "Git 历史内容紧接在顶部胶囊行下面，不再有自己的标题行"
    );

    app.move_view(tab, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.view_placement(tab), ViewPlacement::Right);
    assert_eq!(app.active_right_view(), Some(tab));
    let right = app.terminal_dock_card(app.right_dock());
    assert!(app.layout.git_panel.w > 0.0 && app.layout.git_panel.x >= right.x - 0.5);
    assert!(app.layout.git_panel.right() <= right.right() + 0.5);

    app.move_view(tab, ViewPlacement::Left, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.view_placement(tab), ViewPlacement::Left);
    assert_eq!(
        app.left_active_view(),
        Some(crate::layout::SidebarView::GitHistory)
    );
    let sidebar = app.layout.sidebar;
    assert!(app.layout.git_panel.w > 0.0);
    assert!(
        app.layout.git_panel.x >= sidebar.x - 0.5
            && app.layout.git_panel.right() <= sidebar.right() + 0.5
    );

    app.move_view(tab, ViewPlacement::Bottom, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.view_placement(tab), ViewPlacement::Bottom);
    assert_eq!(app.active_bottom_view(), Some(tab));
    assert_ne!(
        app.left_active_view(),
        Some(crate::layout::SidebarView::GitHistory)
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// 从左侧移到停靠栏时清理左侧视图；Git 历史放入底部后内容只画在底部卡片里，不再叠到左侧栏。
#[test]
fn git_history_moved_from_left_to_bottom_stays_in_the_bottom_card() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let Some((mut app, root)) = panel_app("git-history-left-to-bottom", false) else {
        return;
    };
    let tab = crate::app::AuxTab::GitHistory;
    app.move_view(tab, ViewPlacement::Left, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.view_placement(tab), ViewPlacement::Left);
    app.move_view(tab, ViewPlacement::Bottom, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.view_placement(tab), ViewPlacement::Bottom);
    assert!(
        !app.panels
            .sidebar
            .views
            .contains(&crate::layout::SidebarView::GitHistory),
        "移入底部后不应继续留在左侧视图列表"
    );
    let bottom = app.terminal_dock_card(app.bottom_dock());
    let bar = crate::app::terminal::header_height(bottom);
    assert!(app.layout.git_panel.y >= bottom.y + bar - 0.5);
    assert!(app.layout.git_panel.bottom() <= bottom.bottom() + 0.5);
    // 打开第二个日志：日志标签画在顶部面板栏的胶囊右侧，而不是另起一行。
    app.open_log_document("Second");
    paint(&mut app);
    use crate::app::terminal::HeaderHit;
    assert!(
        app.hits
            .panel_bar
            .iter()
            .flatten()
            .any(|(_, hit)| matches!(hit, HeaderHit::Git(PanelHit::Tab(_)))),
        "日志标签应画在顶部面板栏的胶囊右侧：{:?}",
        app.hits.panel_bar
    );
    let sidebar = app.layout.sidebar;
    if sidebar.w > 0.0 {
        assert!(
            app.layout.git_panel.x >= sidebar.right() - 0.5,
            "底部日志不能画到左侧栏范围内：{:?} / {:?}",
            app.layout.git_panel,
            sidebar
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// 提交视图放到停靠栏底部时内容画在底部卡片里，不能按换过之后的字段画回左侧栏。
#[test]
fn commit_view_in_the_bottom_dock_draws_in_the_bottom_card() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let Some((mut app, root)) = panel_app("commit-view-bottom-dock", false) else {
        return;
    };
    let tab = crate::app::AuxTab::Commit;
    app.move_view(tab, ViewPlacement::Bottom, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.view_placement(tab), ViewPlacement::Bottom);
    assert_eq!(app.active_bottom_view(), Some(tab));
    let dock = app.bottom_dock();
    let card = app.terminal_dock_card(dock);
    let top = card.y + crate::app::terminal::header_height(card);
    let drawn: Vec<_> = app.hits.commit.iter().map(|(rect, _)| *rect).collect();
    assert!(!drawn.is_empty(), "提交视图应绘制出可点击区域");
    for rect in drawn {
        assert!(
            rect.x >= card.x - 1.0 && rect.right() <= card.right() + 1.0,
            "提交视图的命中应位于底部卡片内：{rect:?} / {card:?}"
        );
        assert!(
            rect.y >= top - 1.0 && rect.bottom() <= card.bottom() + 1.0,
            "提交视图应从胶囊行下方开始、不能画到窗口上部：{rect:?} / {card:?} / {top}"
        );
    }
    // 换到右侧视图区时同样从胶囊行下方开始。
    app.move_view(tab, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.view_placement(tab), ViewPlacement::Right);
    let dock = app.right_dock();
    let card = app.terminal_dock_card(dock);
    let top = card.y + crate::app::terminal::header_height(card);
    let drawn: Vec<_> = app.hits.commit.iter().map(|(rect, _)| *rect).collect();
    assert!(!drawn.is_empty());
    for rect in drawn {
        assert!(
            rect.x >= card.x - 1.0 && rect.right() <= card.right() + 1.0,
            "提交视图的命中应位于右侧卡片内：{rect:?} / {card:?}"
        );
        assert!(
            rect.y >= top - 1.0 && rect.bottom() <= card.bottom() + 1.0,
            "右侧提交视图应从胶囊行下方开始：{rect:?} / {card:?} / {top}"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// 提交视图放在底部或右侧视图区时，分支选择器和「⋯」的悬停提示都应使用所在区域的规范几何，
/// 不能退回左侧栏的位置；左侧栏的几何不能和提交视图的几何混用。
#[test]
fn docked_commit_picker_and_tooltip_use_the_commit_panel_geometry() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    use crate::app::{CommitTarget, GitAnchor};
    let Some((mut app, root)) = panel_app("docked-commit-picker-tooltip", false) else {
        return;
    };
    let tab = crate::app::AuxTab::Commit;
    let target = |app: &App, want: fn(&CommitTarget) -> bool| {
        app.hits
            .commit
            .iter()
            .find(|(_, t)| want(t))
            .map(|(rect, _)| *rect)
            .expect("提交视图应画出按钮")
    };
    let is_branch = |t: &CommitTarget| {
        matches!(
            t,
            CommitTarget::Branch | CommitTarget::CurrentBranch | CommitTarget::OtherBranch(_)
        )
    };
    let is_more = |t: &CommitTarget| matches!(t, CommitTarget::More);
    for place in [ViewPlacement::Bottom, ViewPlacement::Right] {
        app.move_view(tab, place, None);
        app.relayout();
        paint(&mut app);
        assert_eq!(app.view_placement(tab), place);
        let card = app.terminal_dock_card(app.view_dock(tab));
        let panel = app.commit_panel_rect();
        assert!(
            panel.x >= card.x - 0.5 && panel.right() <= card.right() + 0.5,
            "{place:?}: 提交视图的规范几何应在停靠卡片内：{panel:?} / {card:?}"
        );
        assert!(
            panel.y >= card.y + crate::app::terminal::header_height(card) - 0.5,
            "{place:?}: 提交视图应从胶囊行下方开始：{panel:?} / {card:?}"
        );
        let branch = target(&app, is_branch);
        let more = target(&app, is_more);
        let parts = app.commit_parts();
        assert!(
            (parts.branch.x - branch.x).abs() < 0.5
                && (parts.branch.y - branch.y).abs() < 0.5
                && parts.branch.right() >= branch.right() - 0.5,
            "{place:?}: 绘制外算出的分支行应包含画出的分支按钮：{:?} / {branch:?}",
            parts.branch
        );
        let tool = parts
            .tools
            .into_iter()
            .find(|(_, t)| is_more(t))
            .map(|(rect, _)| rect)
            .expect("更多按钮");
        assert!(
            (tool.x - more.x).abs() < 0.5
                && (tool.y - more.y).abs() < 0.5
                && (tool.w - more.w).abs() < 0.5,
            "{place:?}: 「⋯」的提示框矩形应与画出的按钮一致：{tool:?} / {more:?}"
        );

        app.open_branch_picker(GitAnchor::Branch);
        app.relayout();
        paint(&mut app);
        assert!(app.overlays.picker.open);
        let picker = app.layout.picker;
        assert!(
            picker.x >= card.x - 0.5 && picker.right() <= card.right() + 0.5,
            "{place:?}: 选择面板应展开在所在停靠栏的横向范围内：{picker:?} / {card:?}"
        );
        assert!(
            picker.y >= branch.bottom() - 0.5,
            "{place:?}: 选择面板应贴在分支按钮下方：{picker:?} / {branch:?}"
        );
        // 关闭选择面板，继续检查另一处位置。
        app.overlays.picker.open = false;
        app.relayout();
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// 提交视图放在右侧或底部、同时另一个停靠栏也打开时，左侧文件树仍应可悬停、可点击；
/// `commit_shown` 只表示当前侧栏区域显示提交视图，不能把左侧文件树的命中吞掉。
#[test]
fn left_tree_stays_clickable_when_commit_view_is_docked_elsewhere() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    use crate::layout::SidebarView;
    let Some((mut app, root)) = git_app("commit-dock-left-tree", false) else {
        return;
    };
    app.show_files();
    paint(&mut app);

    let cases = [
        (ViewPlacement::Right, ViewPlacement::Bottom),
        (ViewPlacement::Bottom, ViewPlacement::Right),
    ];
    for (place, companion) in cases {
        app.move_view(crate::app::AuxTab::Commit, place, None);
        app.move_view(crate::app::AuxTab::Search, companion, None);
        app.relayout();
        paint(&mut app);
        assert_eq!(app.view_placement(crate::app::AuxTab::Commit), place);
        assert_eq!(app.left_active_view(), Some(SidebarView::Files));
        assert!(
            app.terminal_dock_card(app.right_dock()).h > 0.0
                && app.terminal_dock_card(app.bottom_dock()).h > 0.0,
            "右侧和底部停靠栏都应打开"
        );
        // 换入范围之外不认为当前侧栏是提交视图；换入提交视图所在区域时才是。
        assert!(
            !app.commit_shown(),
            "{place:?}: 左侧文件视图不应被当成提交视图"
        );
        let in_commit = match place {
            ViewPlacement::Right => app.with_right_sidebar_layout(|app| app.commit_shown()),
            ViewPlacement::Bottom => app.with_bottom_sidebar_layout(|app| app.commit_shown()),
            _ => unreachable!(),
        };
        assert!(in_commit, "{place:?}: 提交视图所在区域应显示提交视图");

        let (index, path) = {
            let ws = app.editor.workspace.as_ref().expect("工作区");
            ws.rows()
                .iter()
                .enumerate()
                .find(|(_, row)| row.kind != ecode_editor::EntryKind::Dir)
                .map(|(index, row)| (index, row.path.clone()))
                .expect("仓库中应有文件")
        };
        let (x, y) = tree_row_center(&app, index);
        assert!(
            matches!(
                app.hover_at(x, y),
                crate::app::Hover::TreeRow(row) if row == index
            ),
            "{place:?}: 左侧文件树应悬停在文件行上：{:?}",
            app.hover_at(x, y)
        );
        click(&mut app, (x, y));
        assert_eq!(app.focus, Focus::Tree, "{place:?}: 点击应把焦点交给文件树");
        assert_eq!(
            app.editor
                .workspace
                .as_ref()
                .and_then(|ws| ws.current_path()),
            Some(path.as_path()),
            "{place:?}: 点击应选中左侧文件树的文件"
        );
        paint(&mut app);
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// 现场只保留了 Git 历史的停靠视图、没有打开任何日志时，点击底部 Git 历史胶囊应打开日志并显示
/// 底部视图，不能留下空白面板。
#[test]
fn clicking_git_history_capsule_opens_a_log_when_none_is_open() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let Some((mut app, root)) = git_app("git-history-capsule-no-log", false) else {
        return;
    };
    app.config.git_log_placement = Some(ecode_config::LogPlacement::Panel);
    app.git.panel.docked = true;
    app.git.panel.open = false;
    assert!(app.git.panel.docs.is_empty());
    let tab = crate::app::AuxTab::GitHistory;
    app.move_view(crate::app::AuxTab::Search, ViewPlacement::Bottom, None);
    app.relayout();
    app.panels.views.bottom.push(tab);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.active_bottom_view(), Some(crate::app::AuxTab::Search));
    assert!(app.git.panel.docs.is_empty());
    assert_eq!(app.layout.git_panel.h, 0.0);
    let dock = app.bottom_dock();
    let (rect, _) = app
        .dock_view_tabs(dock)
        .into_iter()
        .find(|(_, t)| *t == tab)
        .expect("底部应有 Git 历史胶囊");
    click(&mut app, (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0));
    paint(&mut app);
    assert!(!app.git.panel.docs.is_empty(), "点击胶囊应打开日志");
    assert_eq!(app.active_bottom_view(), Some(tab));
    assert!(app.terminal.dock(dock).open);
    let card = app.terminal_dock_card(dock);
    let top = card.y + crate::app::terminal::header_height(card);
    assert!(app.layout.git_panel.w > 0.0 && app.layout.git_panel.h > 0.0);
    assert!(
        app.layout.git_panel.x >= card.x - 0.5
            && app.layout.git_panel.right() <= card.right() + 0.5
            && app.layout.git_panel.y >= top - 0.5
            && app.layout.git_panel.bottom() <= card.bottom() + 0.5,
        "Git 历史应画在底部卡片内：{:?} / {:?}",
        app.layout.git_panel,
        card
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// Git 历史在底部或右侧停靠栏时，右键点击视图胶囊应弹出移动菜单。
#[test]
fn git_history_capsule_opens_context_menu_on_right_click() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let Some((mut app, root)) = panel_app("git-history-capsule-context", false) else {
        return;
    };
    let tab = crate::app::AuxTab::GitHistory;
    for place in [ViewPlacement::Bottom, ViewPlacement::Right] {
        app.move_view(tab, place, None);
        app.relayout();
        paint(&mut app);
        let dock = app.view_dock(tab);
        let (rect, _) = app
            .dock_view_tabs(dock)
            .into_iter()
            .find(|(_, t)| *t == tab)
            .expect("Git 历史胶囊");
        right_click(&mut app, (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0));
        let menu = app
            .overlays
            .context_menu
            .take()
            .expect("Git 历史胶囊右键菜单");
        assert_eq!(
            menu.target,
            crate::app::input::context_menu::MenuTarget::AuxTab(tab)
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// 关闭 Git 模块会一并关闭 Git 历史并移除视图；再从设置开启 Git 历史时自动开启 Git 模块，
/// 并立即在底部打开 Git 历史面板。
#[test]
fn git_history_module_toggle_auto_enables_git_and_opens_panel() {
    let Some((mut app, root)) = git_app("git-history-module-toggle", false) else {
        return;
    };
    let tab = crate::app::AuxTab::GitHistory;
    app.config.git_log_placement = Some(ecode_config::LogPlacement::Panel);
    app.git.panel.docked = true;
    app.git_refresh();
    assert!(app.git_enabled());
    assert!(app.git_history_module_enabled());
    app.settings_toggle(Setting::GitModule);
    assert!(!app.git_enabled());
    assert!(!app.git_history_module_enabled());
    assert!(!app.aux_tabs_in(app.bottom_dock()).contains(&tab));

    app.settings_toggle(Setting::GitHistoryModule);
    paint(&mut app);
    assert!(app.git_enabled(), "开启 Git 历史应自动开启 Git 模块");
    assert!(app.git_history_module_enabled());
    assert_eq!(app.shown_aux_tab_in(app.bottom_dock()), Some(tab));
    assert!(app.aux_tabs_in(app.bottom_dock()).contains(&tab));
    assert!(!app.git.panel.docs.is_empty(), "打开 Git 历史应显示日志");
    let _ = std::fs::remove_dir_all(root);
}
