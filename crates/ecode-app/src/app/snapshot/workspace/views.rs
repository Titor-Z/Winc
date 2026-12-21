//! 左右侧栏视图停靠：拖动、右键菜单、空白右侧视图区和大纲位置。

use super::*;
use crate::app::input::context_menu::{MenuCommand, MenuEntry, MenuTarget};
use crate::app::terminal::Dock;
use crate::app::workspace::aux_tabs::{AuxDrop, AuxTab, ViewPlacement};

fn view_commands(app: &mut App, target: MenuTarget) -> Vec<MenuCommand> {
    app.open_context_menu(target, (20.0, 20.0));
    let menu = app.overlays.context_menu.take().unwrap();
    (menu.entries.into_iter())
        .filter_map(|entry| match entry {
            MenuEntry::Item(command, _) => Some(command),
            _ => None,
        })
        .collect()
}

#[test]
fn a_view_can_be_dragged_from_the_left_to_the_right_and_back() {
    let dir = sample_folder("view-drag-sides");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    assert_eq!(app.left_views(), [SidebarView::Files, SidebarView::Search]);
    assert!(app.right_views().is_empty());
    assert!(!app.outline_docked());
    // 大纲默认在文件树下方。
    assert!(app.layout.outline.h > 0.0);

    // 把左侧的文件标签拖到编辑区右边缘：移到右侧并打开视图区。
    let files_tab = app.sidebar_tabs()[0].0;
    app.on_mouse_move(files_tab.x + 4.0, files_tab.y + 4.0);
    app.on_mouse_down(MouseButton::Left);
    let target = (app.layout.editor.right() - 20.0, app.layout.editor.y + 80.0);
    app.on_mouse_move(target.0 - 40.0, target.1);
    app.on_mouse_move(target.0, target.1);
    app.on_mouse_up(MouseButton::Left);
    assert_eq!(app.left_views(), [SidebarView::Search]);
    assert_eq!(app.right_views(), [AuxTab::Files]);
    assert_eq!(app.active_right_view(), Some(AuxTab::Files));
    assert_eq!(app.right_dock(), Dock::Other);
    assert!(app.terminal.other.open);
    paint(&mut app);
    assert!(app.layout.right_sidebar.w > 0.0);
    assert!(app.layout.right_tree.h > 0.0);

    // 右侧文件视图也能正常命中文件树行。
    assert!(app.layout.right_tree.contains(target.0, target.1));

    // 右键菜单给右侧视图「移到左侧栏」。
    let menu = view_commands(&mut app, MenuTarget::AuxTab(AuxTab::Files));
    assert!(menu.contains(&MenuCommand::MoveView(AuxTab::Files, ViewPlacement::Left)));
    assert!(!menu.contains(&MenuCommand::MoveView(AuxTab::Files, ViewPlacement::Right)));
    app.move_view(AuxTab::Files, ViewPlacement::Left, None);
    assert_eq!(app.left_views(), [SidebarView::Search, SidebarView::Files]);
    assert!(app.right_views().is_empty());
    assert_eq!(app.active_right_view(), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn outline_moves_between_files_bottom_and_right_views() {
    let dir = sample_folder("view-outline");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    assert!(!app.outline_docked());
    let menu = view_commands(&mut app, MenuTarget::OutlineHeader);
    assert_eq!(
        menu,
        [
            MenuCommand::MoveView(AuxTab::Outline, ViewPlacement::Right),
            MenuCommand::MoveView(AuxTab::Outline, ViewPlacement::Bottom),
        ]
    );
    app.move_view(AuxTab::Outline, ViewPlacement::Right, None);
    assert!(app.outline_docked());
    assert_eq!(app.right_views(), [AuxTab::Outline]);
    assert_eq!(app.active_right_view(), Some(AuxTab::Outline));
    paint(&mut app);
    assert!(app.layout.outline.w > 0.0);
    assert_eq!(app.layout.outline.y, crate::theme::TOP_BAR_END);
    assert!(app.layout.tree.h > 0.0);

    let menu = view_commands(&mut app, MenuTarget::AuxTab(AuxTab::Outline));
    assert!(menu.contains(&MenuCommand::MoveView(AuxTab::Outline, ViewPlacement::Left)));
    assert!(menu.contains(&MenuCommand::MoveView(
        AuxTab::Outline,
        ViewPlacement::FilesBottom
    )));
    app.move_view(AuxTab::Outline, ViewPlacement::FilesBottom, None);
    assert!(!app.outline_docked());
    assert!(app.right_views().is_empty());
    paint(&mut app);
    assert!(app.layout.outline.h > 0.0);
    assert!(app.layout.tree.bottom() <= app.layout.outline.y + 0.1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_right_panel_can_open_empty_with_a_drop_hint() {
    let dir = sample_folder("view-empty-right");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    assert!(app.other_terminal_button());
    app.toggle_other_terminal_dock();
    app.relayout();
    paint(&mut app);
    assert!(app.terminal.other.open);
    assert!(app.right_views().is_empty());
    assert!(app.active_right_view().is_none());
    assert!(app.layout.other_terminal.w > 0.0);
    assert!(app.layout.other_terminal.h > 0.0);
    let hits: Vec<_> = app
        .hits
        .terminal_groups
        .iter()
        .flatten()
        .chain(app.hits.terminal.iter())
        .chain(app.hits.panel_bar.iter().flatten())
        .map(|(_, hit)| *hit)
        .collect();
    assert!(
        !hits.contains(&crate::app::terminal::HeaderHit::New),
        "空的右侧面板不应显示默认的新建终端「+」：{hits:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn right_view_order_and_outline_side_survive_a_session_roundtrip() {
    let dir = sample_folder("view-session");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    app.move_view(AuxTab::Search, ViewPlacement::Right, None);
    app.move_view(AuxTab::Outline, ViewPlacement::Right, None);
    app.move_view(AuxTab::Files, ViewPlacement::Right, None);
    assert_eq!(
        app.right_views(),
        [AuxTab::Search, AuxTab::Outline, AuxTab::Files]
    );
    let saved = app.aux_session().unwrap();
    assert_eq!(saved.right_views, ["search", "outline", "files"]);
    assert_eq!(saved.right_active.as_deref(), Some("files"));
    app.panels.views = Default::default();
    app.panels.sidebar.views = crate::layout::BASE_VIEWS.to_vec();
    app.panels.sidebar.view = SidebarView::Files;
    app.restore_aux_session(Some(&saved));
    assert_eq!(
        app.right_views(),
        [AuxTab::Search, AuxTab::Outline, AuxTab::Files]
    );
    assert_eq!(app.active_right_view(), Some(AuxTab::Files));
    assert!(app.outline_docked());
    assert!(app.left_views().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dropping_a_right_view_on_the_left_sidebar_uses_the_same_move_path() {
    let dir = sample_folder("view-drop");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    app.move_view(AuxTab::Files, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    let sidebar = app.layout.sidebar;
    let found = app.aux_drop_at(AuxTab::Files, sidebar.x + 20.0, sidebar.y + 80.0);
    assert!(matches!(
        found,
        Some((AuxDrop::Place(ViewPlacement::Left, _), _))
    ));
    app.drop_aux_tab(AuxTab::Files, found.unwrap().0);
    assert!(app.left_views().contains(&SidebarView::Files));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_right_file_view_scrolls_with_the_wheel_and_shows_its_scrollbar() {
    let dir = sample_folder("view-right-scroll");
    for i in 0..80 {
        std::fs::write(dir.join(format!("scroll-{i:03}.txt")), "x").unwrap();
    }
    let mut app = app_with(&dir, false);
    paint(&mut app);
    app.move_view(AuxTab::Files, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    assert!(app.layout.right_tree.h > 0.0);
    assert!(app.panels.tree.scroll == 0.0);

    let tree = app.layout.right_tree;
    let x = tree.right() - 4.0;
    let y = tree.y + 20.0;
    app.on_mouse_move(x, y);
    app.on_wheel_event(
        MouseScrollDelta::LineDelta(0.0, -6.0),
        winit::event::TouchPhase::Moved,
    );
    assert!(
        app.panels.tree.scroll > 0.0,
        "在右侧文件视图上滚动滚轮应滚到下面"
    );
    let after_wheel = app.panels.tree.scroll;
    paint(&mut app);
    // 右侧视图区的滚动条也能拖：按住右边缘向下拖后滚动位置继续变化。
    app.on_mouse_move(x, tree.y + 20.0);
    app.on_mouse_down(MouseButton::Left);
    app.on_mouse_move(x, tree.y + 160.0);
    app.on_mouse_up(MouseButton::Left);
    assert!(
        app.panels.tree.scroll != after_wheel,
        "拖动右侧文件视图的滚动条应改变滚动位置"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 左右两侧都显示带项目名和分支胶囊的视图时，两侧各有自己的命中区域：点击左侧控件在左侧弹出
/// 菜单或分支选择器，点击右侧控件在右侧弹出，互不覆盖。
#[cfg(unix)]
#[test]
fn project_and_branch_hits_are_kept_separately_on_both_sides() {
    use crate::app::input::context_menu::MenuTarget;

    let dir = sample_folder("view-both-context-bars");
    if !crate::app::snapshot::git::make_repo(&dir) {
        return;
    }
    let mut app = app_with(&dir, false);
    app.config.git_enabled = Some(false);
    app.settings_toggle(Setting::GitModule);
    if app.git.root.is_none() {
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    paint(&mut app);
    app.show_files();
    app.move_view(AuxTab::Files, ViewPlacement::Right, None);
    app.set_sidebar_view(SidebarView::Search);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.left_active_view(), Some(SidebarView::Search));
    assert_eq!(app.active_right_view(), Some(AuxTab::Files));

    let left = app.layout.sidebar;
    let right = app.layout.right_sidebar;
    assert!(app.hits.project.w > 0.0 && app.hits.project.right() <= left.right() + 0.5);
    assert!(app.hits.right_project.w > 0.0 && app.hits.right_project.x >= right.x - 0.5);
    // 搜索视图不画分支胶囊；右侧文件视图的分支胶囊单独记在右侧命中里。
    assert!(app.hits.branch.is_none());
    let right_branch = app.hits.right_branch.expect("右侧文件视图的分支胶囊");
    assert!(right_branch.x >= right.x - 0.5);

    // 左侧项目名：项目菜单从左侧按钮下方弹出。
    let project = app.hits.project;
    click(&mut app, (project.x + 4.0, project.y + 4.0));
    let menu = app.overlays.context_menu.take().expect("左侧项目菜单");
    assert_eq!(menu.target, MenuTarget::Project);
    let popup = menu.popup.expect("测试窗口中没有系统菜单，使用自绘菜单");
    assert!(popup.at.0 <= left.right(), "菜单应出现在左侧：{:?}", popup);
    app.overlays.context_menu = None;
    paint(&mut app);

    // 右侧项目名：同一个菜单目标，但从右侧按钮下方弹出，不挡住左侧命中。
    let project = app.hits.right_project;
    click(&mut app, (project.x + 4.0, project.y + 4.0));
    let menu = app.overlays.context_menu.take().expect("右侧项目菜单");
    assert_eq!(menu.target, MenuTarget::Project);
    let popup = menu.popup.expect("自绘菜单");
    assert!(popup.at.0 >= right.x - 0.5, "菜单应出现在右侧：{:?}", popup);
    app.overlays.context_menu = None;
    paint(&mut app);

    // 右侧分支胶囊：从右侧胶囊下方展开，选择面板落在右侧。
    let branch = app.hits.right_branch.expect("右侧分支胶囊");
    click(
        &mut app,
        (branch.x + branch.w / 2.0, branch.y + branch.h / 2.0),
    );
    assert!(app.overlays.picker.open && app.branch_picker_from(crate::app::GitAnchor::Sidebar));
    assert!(
        app.layout.picker.x >= right.x - 0.5,
        "右侧分支选择面板应在右侧：{:?}",
        app.layout.picker
    );
    app.close_picker();
    let _ = std::fs::remove_dir_all(&dir);
}

/// 搜索视图移到右侧后，点搜索下方空白处不能按右侧栏矩形的高度去命中左侧文件树的行、打开
/// 左侧对应位置的文件。
#[test]
fn clicking_blank_in_the_right_search_view_does_not_open_a_left_tree_file() {
    let dir = sample_folder("view-right-search-blank");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    let before = app.editor.active().and_then(|doc| doc.path.clone());
    app.move_view(AuxTab::Search, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.left_active_view(), Some(SidebarView::Files));
    assert_eq!(app.active_right_view(), Some(AuxTab::Search));

    // 在右侧搜索面板的结果区域里找一处空白（没有结果行），同时左侧文件树在同一个纵坐标
    // 上正好有一行文件。
    let results = app.with_right_sidebar_layout(|app| app.panel_parts().results);
    let y = {
        let mut y = results.y + 1.0;
        loop {
            assert!(y < results.bottom(), "搜索面板里应有空白区域");
            let blank = app.with_right_sidebar_layout(|app| app.result_row_at(y).is_none());
            if blank && app.tree_row_at(y).is_some() {
                break y;
            }
            y += 2.0;
        }
    };
    click(&mut app, (results.x + 20.0, y));
    assert_eq!(
        app.editor.active().and_then(|doc| doc.path.clone()),
        before,
        "点击右侧搜索空白不应打开左侧文件树中同一高度的文件"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 右侧视图区显示辅助标签（文件、搜索等）时，标题栏不再显示「隐藏右侧辅助栏」的收起按钮；
/// 切回终端面板时仍保留。
#[test]
fn right_aux_view_header_has_no_hide_button() {
    use crate::app::terminal::HeaderHit;

    let dir = sample_folder("view-right-aux-no-hide");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    app.move_view(AuxTab::Search, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.active_right_view(), Some(AuxTab::Search));
    let hits = || {
        app.hits
            .terminal_groups
            .iter()
            .flatten()
            .chain(app.hits.terminal.iter())
            .chain(app.hits.panel_bar.iter().flatten())
            .map(|(_, hit)| *hit)
            .collect::<Vec<_>>()
    };
    let shown = hits();
    assert!(
        shown.contains(&HeaderHit::Maximize),
        "右侧辅助标签仍保留最大化按钮：{shown:?}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// 左侧文件视图、右侧搜索视图同时显示时，点右侧项目名只弹项目菜单，不会点开左侧文件树中
/// 同一高度的文件；左侧项目名也不会跟着画成按下的样子。
#[test]
fn clicking_the_right_project_does_not_activate_the_left_tree_or_left_project() {
    use crate::app::input::context_menu::MenuTarget;

    let dir = sample_folder("view-right-project-left-files");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    let before = app.editor.active().and_then(|doc| doc.path.clone());
    app.move_view(AuxTab::Search, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.left_active_view(), Some(SidebarView::Files));
    assert_eq!(app.active_right_view(), Some(AuxTab::Search));

    let project = app.hits.right_project;
    assert!(project.w > 0.0);
    let left_project = app.hits.project;
    assert!(
        left_project.right() <= app.layout.sidebar.right() + 0.5,
        "左侧项目命中仍在左侧"
    );
    let (x, y) = (project.x + 4.0, project.y + 4.0);
    assert!(
        !left_project.contains(x, y),
        "左侧项目命中不应与右侧项目重合"
    );
    click(&mut app, (x, y));
    let menu = app.overlays.context_menu.take().expect("右侧项目菜单");
    assert_eq!(menu.target, MenuTarget::Project);
    assert!(
        app.overlays.project_menu_right,
        "项目菜单应记为从右侧打开，只有右侧按钮画成按下状态"
    );
    assert_eq!(
        app.editor.active().and_then(|doc| doc.path.clone()),
        before,
        "点右侧项目名不应打开左侧文件树中的文件"
    );
    app.overlays.context_menu = None;
    let _ = std::fs::remove_dir_all(&dir);
}

/// 视图可以停到底部视图区；底部显示胶囊标签，没有视图时保持空白。
#[test]
fn bottom_dock_hosts_views_with_capsules() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let dir = sample_folder("view-bottom-capsules");
    let mut app = app_with(&dir, false);
    // 默认问题面板会展开底部；本测试只看手动放入的底部视图胶囊。
    app.config.problems_enabled = Some(false);
    app.hide_problems_view();
    app.config.output_enabled = Some(false);
    app.hide_output_view();
    paint(&mut app);
    assert!(!app.terminal.dock(app.bottom_dock()).open);
    app.show_files();
    app.move_view(AuxTab::Search, ViewPlacement::Bottom, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.active_bottom_view(), Some(AuxTab::Search));
    let dock = app.bottom_dock();
    let card = app.terminal_dock_card(dock);
    assert!(card.h > 0.0, "底部视图区应展开");
    let tabs = app.dock_view_tabs(dock);
    assert!(
        tabs.iter().any(|(_, tab)| *tab == AuxTab::Search),
        "底部应有搜索胶囊：{tabs:?}"
    );
    // 视图画在底部区域里，不再占用右侧。
    assert!(app.active_right_view().is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

/// 右侧停靠栏的标题行与顶栏同一行：Windows 命中测试须把整条标题行及其中的视图胶囊、
/// 终端标签、操作按钮都划为客户区，否则胶囊会被当作标题栏，无法点击、拖动和右键。
#[test]
fn right_dock_header_is_client_area_for_windows_hit_test() {
    use crate::app::terminal::HeaderHit;
    let dir = sample_folder("view-right-dock-caption");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    app.move_view(AuxTab::Search, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    let dock = app.right_dock();
    let card = app.terminal_dock_card(dock);
    assert!(
        card.y < crate::theme::TOP_BAR_END,
        "右侧面板标题行应在顶栏行内"
    );
    let header = Rect::new(
        card.x,
        card.y,
        card.w,
        crate::app::terminal::header_height(card),
    );
    let controls = app.caption_controls();
    assert!(
        controls
            .iter()
            .any(|r| r.contains(header.x + 1.0, header.y + 1.0)
                && r.contains(header.right() - 1.0, header.bottom() - 1.0)),
        "右侧面板标题行应整条划为客户区：{header:?} / {controls:?}"
    );
    // 胶囊中心位于客户区，Windows 命中测试返回 HTCLIENT，而不是标题栏 HTCAPTION。
    let (capsule, _) = app
        .dock_view_tabs(dock)
        .into_iter()
        .find(|(_, tab)| *tab == AuxTab::Search)
        .expect("右侧搜索胶囊");
    let (x, y) = (capsule.x + capsule.w / 2.0, capsule.y + capsule.h / 2.0);
    assert!(
        controls.iter().any(|r| r.contains(x, y)),
        "右侧胶囊中心应落在客户区：{capsule:?} / {controls:?}"
    );
    let hits: Vec<_> = app
        .hits
        .panel_bar
        .iter()
        .flatten()
        .map(|(_, hit)| *hit)
        .collect();
    assert!(
        hits.contains(&HeaderHit::AuxTab(AuxTab::Search)),
        "{hits:?}"
    );
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::HTCLIENT;
        let zoom = app.zoom();
        let hit = app.window_hit_test();
        let window = app.layout.window;
        assert_eq!(
            hit.hit(x * zoom, y * zoom, window.w * zoom, window.h * zoom, false),
            HTCLIENT
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 终端是停靠栏里的独立视图：有停靠终端时显示「终端」胶囊，可以从视图切到终端，移入编辑区
/// 后胶囊消失，底部只剩其他视图或空白。
#[cfg(unix)]
#[test]
fn terminal_is_a_capsule_view_in_the_bottom_dock() {
    use crate::app::terminal::HeaderHit;
    let dir = sample_folder("view-bottom-terminal-capsule");
    let mut app = app_with(&dir, false);
    let _term = crate::app::snapshot::terminal::show_terminal(&mut app, "hi\r\n");
    app.set_sidebar_view(SidebarView::Search);
    app.move_view(
        AuxTab::Search,
        crate::app::workspace::aux_tabs::ViewPlacement::Bottom,
        None,
    );
    app.relayout();
    paint(&mut app);
    let dock = app.bottom_dock();
    let terminal = app.dock_terminal_tab(dock).expect("底部终端胶囊");
    let tabs = app.dock_view_tabs(dock);
    assert!(tabs.iter().any(|(_, tab)| *tab == AuxTab::Search));
    assert_eq!(app.active_bottom_view(), Some(AuxTab::Search));
    let hits: Vec<_> = app
        .hits
        .terminal_groups
        .iter()
        .flatten()
        .chain(app.hits.terminal.iter())
        .chain(app.hits.panel_bar.iter().flatten())
        .map(|(_, hit)| *hit)
        .collect();
    assert!(hits.contains(&HeaderHit::Terminal(dock)), "{hits:?}");
    // 点「终端」胶囊切回终端，再次点搜索胶囊回到搜索视图。
    click(
        &mut app,
        (terminal.x + terminal.w / 2.0, terminal.y + terminal.h / 2.0),
    );
    assert_eq!(app.active_bottom_view(), None);
    assert_eq!(app.focus, Focus::Terminal);
    paint(&mut app);
    let search = app
        .dock_view_tabs(dock)
        .into_iter()
        .find(|(_, tab)| *tab == AuxTab::Search)
        .unwrap()
        .0;
    click(
        &mut app,
        (search.x + search.w / 2.0, search.y + search.h / 2.0),
    );
    assert_eq!(app.active_bottom_view(), Some(AuxTab::Search));
    let _ = std::fs::remove_dir_all(&dir);
}

/// 终端移到编辑区后，底部不再显示「终端」胶囊；底部没有其他视图时是空白。
#[cfg(unix)]
#[test]
fn moving_terminal_to_editor_hides_the_bottom_terminal_capsule() {
    let dir = sample_folder("view-bottom-terminal-editor");
    let mut app = app_with(&dir, false);
    app.config.problems_enabled = Some(false);
    app.hide_problems_view();
    app.config.output_enabled = Some(false);
    app.hide_output_view();
    assert!(!app.terminal.dock(app.bottom_dock()).open);
    assert!(app.terminal.tabs.is_empty(), "默认不自动创建终端");
    let _term = crate::app::snapshot::terminal::show_terminal(&mut app, "hi\r\n");
    paint(&mut app);
    let dock = app.bottom_dock();
    assert!(app.dock_terminal_tab(dock).is_some());
    app.move_terminal_to_editor();
    app.relayout();
    paint(&mut app);
    assert!(
        app.dock_terminal_tab(dock).is_none(),
        "终端移到编辑区后底部不应再有终端胶囊"
    );
    assert_eq!(app.active_bottom_view(), None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 关闭最后一个终端标签后：底部自动折叠，「终端」胶囊不消失；再次打开底部会自己建终端。
#[cfg(unix)]
#[test]
fn closing_last_terminal_keeps_the_capsule_and_collapses_the_bottom_panel() {
    use crate::app::terminal::HeaderHit;
    let dir = sample_folder("view-bottom-terminal-close");
    let mut app = app_with(&dir, false);
    app.config.problems_enabled = Some(false);
    app.hide_problems_view();
    app.config.output_enabled = Some(false);
    app.hide_output_view();
    let _term = crate::app::snapshot::terminal::show_terminal(&mut app, "hi\r\n");
    paint(&mut app);
    let dock = app.bottom_dock();
    assert!(app.terminal.dock(dock).open);
    assert!(app.terminal_capsule_shown(dock));
    assert!(
        app.hits
            .terminal
            .iter()
            .any(|(_, hit)| *hit == HeaderHit::New),
        "终端标签栏保留 +"
    );
    app.close_terminal_tab_shown(0);
    app.relayout();
    paint(&mut app);
    assert!(app.terminal.tabs.is_empty(), "关闭后没有终端标签");
    assert!(app.terminal.dock_has_tabs(dock) == false);
    assert!(
        app.terminal_capsule_shown(dock),
        "关闭终端后底部胶囊组里的「终端」按钮不能消失"
    );
    assert!(
        !app.terminal.dock(dock).open,
        "没有其他底部视图时自动折叠底部"
    );
    // 再次打开底部：自动新建终端。
    app.click_terminal_button();
    app.relayout();
    paint(&mut app);
    assert!(app.terminal.dock(dock).open);
    assert!(app.dock_terminal_tab(dock).is_some());
    assert!(
        !app.terminal.want.is_empty() || !app.terminal.tabs.is_empty(),
        "重新打开底部面板会自己打开终端"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 右侧栏打开时，底部终端的标签栏、+ 和操作按钮仍可点击；底部面板只有顶部一行，终端的
/// 标签栏画在胶囊右侧，不再有第二行标题栏。
#[cfg(unix)]
#[test]
fn right_sidebar_open_does_not_block_bottom_terminal_header_hits() {
    use crate::app::terminal::HeaderHit;
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let dir = sample_folder("view-right-open-bottom-terminal");
    let mut app = app_with(&dir, false);
    let _term = crate::app::snapshot::terminal::show_terminal(&mut app, "hi\r\n");
    app.move_view(AuxTab::Search, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.active_right_view(), Some(AuxTab::Search));
    let dock = app.bottom_dock();
    let card = app.terminal_dock_card(dock);
    let bar = crate::app::terminal::header_height(card);
    let all: Vec<_> = app
        .hits
        .terminal_groups
        .iter()
        .flatten()
        .chain(app.hits.terminal.iter())
        .chain(app.hits.panel_bar.iter().flatten())
        .copied()
        .collect();
    let new = all
        .iter()
        .find(|(_, hit)| *hit == HeaderHit::New)
        .map(|(rect, _)| *rect)
        .expect("底部终端应显示 +");
    assert!(
        new.y >= card.y && new.bottom() <= card.y + bar + 0.5,
        "+ 应画在顶部这一行里：{new:?} / {card:?}"
    );
    let before = app.terminal.tabs.len();
    click(&mut app, (new.x + new.w / 2.0, new.y + new.h / 2.0));
    assert!(
        app.terminal.tabs.len() > before || !app.terminal.want.is_empty(),
        "右侧栏打开时点底部的 + 应新建终端"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 状态栏的通知按钮位于最右端，SSH 按钮位于最左端并可点击；右下角不再有 Git 历史开关。
#[test]
fn notices_is_rightmost_and_remote_status_button_is_leftmost() {
    use crate::app::StatusItem;
    let dir = sample_folder("status-bar-ends");
    let mut app = app_with(&dir, false);
    app.config.remote_enabled = Some(true);
    app.relayout();
    paint(&mut app);
    let bar = app.layout.status;
    let hits = &app.hits.status;
    let notices = hits
        .iter()
        .find(|(_, item)| *item == StatusItem::Notices)
        .map(|(rect, _)| *rect)
        .expect("通知按钮");
    let remote = hits
        .iter()
        .find(|(_, item)| *item == StatusItem::Remote)
        .map(|(rect, _)| *rect)
        .expect("SSH 按钮");
    for (rect, _) in hits {
        assert!(
            notices.right() >= rect.right() - 0.5,
            "通知按钮应在最右端：{notices:?} / {rect:?}"
        );
        assert!(
            remote.x <= rect.x + 0.5,
            "SSH 按钮应在最左端：{remote:?} / {rect:?}"
        );
    }
    assert!(notices.right() <= bar.right() && notices.right() > bar.right() - 20.0);
    assert!(remote.x >= bar.x - 0.5 && remote.x < bar.x + 8.0);
    assert_eq!(
        app.hover_at(remote.x + remote.w / 2.0, remote.y + remote.h / 2.0),
        Hover::Status(StatusItem::Remote)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 搜索视图放入底部后应正常绘制：右侧面板即使保存着已收起的活动视图，也不能挡住底部搜索。
#[test]
fn search_view_in_bottom_draws_even_when_right_dock_keeps_hidden_view() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let dir = sample_folder("view-bottom-search-hidden-right");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    app.move_view(AuxTab::Files, ViewPlacement::Right, None);
    app.relayout();
    paint(&mut app);
    let right = app.right_dock();
    app.set_dock_open(right, false);
    app.relayout();
    app.move_view(AuxTab::Search, ViewPlacement::Bottom, None);
    app.relayout();
    paint(&mut app);
    assert!(!app.terminal.dock(right).open);
    assert_eq!(app.active_right_view(), Some(AuxTab::Files));
    assert_eq!(app.active_bottom_view(), Some(AuxTab::Search));
    let dock = app.bottom_dock();
    assert!(app.terminal.dock(dock).open);
    let card = app.terminal_dock_card(dock);
    let top = card.y + crate::app::terminal::header_height(card);
    let project = app.hits.bottom_project;
    assert!(
        project.w > 0.0 && project.y >= top - 0.5 && project.bottom() <= card.bottom() + 0.5,
        "底部搜索的项目栏应画在底部卡片内：{project:?} / {card:?}"
    );
    let parts = app.with_bottom_sidebar_layout(|app| app.panel_parts());
    assert!(
        parts.query.y >= top - 0.5 && parts.results.bottom() <= card.bottom() + 0.5,
        "底部搜索的输入框和结果区应在底部卡片内：{:?} / {:?} / {card:?}",
        parts.query,
        parts.results
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 右侧与底部同时显示侧栏样式视图时，两侧都按各自的停靠栏几何绘制。
#[test]
fn right_and_bottom_sidebar_views_draw_together() {
    use crate::app::workspace::aux_tabs::ViewPlacement;
    let dir = sample_folder("view-right-bottom-sidebar-views");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    app.move_view(AuxTab::Files, ViewPlacement::Right, None);
    app.move_view(AuxTab::Search, ViewPlacement::Bottom, None);
    app.relayout();
    paint(&mut app);
    assert_eq!(app.active_right_view(), Some(AuxTab::Files));
    assert_eq!(app.active_bottom_view(), Some(AuxTab::Search));
    let right = app.right_dock();
    let bottom = app.bottom_dock();
    let right_card = app.terminal_dock_card(right);
    let bottom_card = app.terminal_dock_card(bottom);
    assert!(
        app.hits.right_project.w > 0.0
            && app.hits.right_project.x >= right_card.x - 0.5
            && app.hits.right_project.right() <= right_card.right() + 0.5,
        "右侧文件视图应绘制：{:?} / {right_card:?}",
        app.hits.right_project
    );
    assert!(
        app.hits.bottom_project.w > 0.0
            && app.hits.bottom_project.x >= bottom_card.x - 0.5
            && app.hits.bottom_project.right() <= bottom_card.right() + 0.5,
        "底部搜索视图应绘制：{:?} / {bottom_card:?}",
        app.hits.bottom_project
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// 右侧与底部停靠栏的视图胶囊可以右键弹出移动菜单，终端胶囊右键弹出终端标签菜单。
#[cfg(unix)]
#[test]
fn dock_view_capsules_open_context_menu_on_right_click() {
    use crate::app::terminal::HeaderHit;
    let dir = sample_folder("view-dock-capsule-context");
    let mut app = app_with(&dir, false);
    paint(&mut app);

    // 搜索视图：右侧和底部都能右键。
    for place in [ViewPlacement::Right, ViewPlacement::Bottom] {
        app.move_view(AuxTab::Search, place, None);
        app.relayout();
        paint(&mut app);
        let dock = app.view_dock(AuxTab::Search);
        let (rect, _) = app
            .dock_view_tabs(dock)
            .into_iter()
            .find(|(_, tab)| *tab == AuxTab::Search)
            .expect("搜索胶囊");
        right_click(&mut app, (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0));
        let menu = app.overlays.context_menu.take().expect("搜索胶囊右键菜单");
        assert_eq!(menu.target, MenuTarget::AuxTab(AuxTab::Search));
        let commands: Vec<_> = menu
            .entries
            .into_iter()
            .filter_map(|entry| match entry {
                MenuEntry::Item(command, _) => Some(command),
                _ => None,
            })
            .collect();
        assert!(commands.contains(&MenuCommand::MoveView(AuxTab::Search, ViewPlacement::Left)));
        let other = if place == ViewPlacement::Right {
            ViewPlacement::Bottom
        } else {
            ViewPlacement::Right
        };
        assert!(commands.contains(&MenuCommand::MoveView(AuxTab::Search, other)));
    }

    // 大纲：底部胶囊右键。
    app.move_view(AuxTab::Outline, ViewPlacement::Bottom, None);
    app.relayout();
    paint(&mut app);
    let dock = app.bottom_dock();
    let (rect, _) = app
        .dock_view_tabs(dock)
        .into_iter()
        .find(|(_, tab)| *tab == AuxTab::Outline)
        .expect("大纲胶囊");
    right_click(&mut app, (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0));
    let menu = app.overlays.context_menu.take().expect("大纲胶囊右键菜单");
    assert_eq!(menu.target, MenuTarget::AuxTab(AuxTab::Outline));

    // 终端胶囊：右键弹出终端标签菜单。
    let _term = crate::app::snapshot::terminal::show_terminal(&mut app, "hi\r\n");
    paint(&mut app);
    let dock = app.bottom_dock();
    let rect = app.dock_terminal_tab(dock).expect("底部终端胶囊");
    let terminal_id = app.terminal.tab().expect("终端标签").id;
    right_click(&mut app, (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0));
    let menu = app.overlays.context_menu.take().expect("终端胶囊右键菜单");
    assert_eq!(menu.target, MenuTarget::TerminalTab(terminal_id));
    let bar_hits: Vec<_> = app
        .hits
        .panel_bar
        .iter()
        .flatten()
        .map(|(_, h)| *h)
        .collect();
    assert!(bar_hits.contains(&HeaderHit::Terminal(dock)));
    let _ = std::fs::remove_dir_all(&dir);
}
