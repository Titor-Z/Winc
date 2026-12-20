//! Git 模块整体的测试：开关、文件树装饰、上下文栏、视图切换、切换目录与损坏的仓库。

use super::*;

/// 唯一的日志标签（`path` 为真时是文件历史）。
fn log(app: &App, path: bool) -> &ecode_editor::git::log::LogView {
    let docs = app.editor.documents.iter();
    let mut views = docs.filter_map(|d| d.log.as_deref());
    views.find(|v| v.query.path.is_some() == path).unwrap()
}

/// 换仓库时日志跟着换、从头读取，筛选清空、选中新仓库的 `HEAD`；文件历史留在它的仓库，
/// 切到它时跟回去。
#[test]
fn the_log_follows_the_repository_and_file_histories_stay() {
    let dir = search_folder("git-log-repositories");
    let (a, b) = (dir.join("a"), dir.join("b"));
    for repo in [&a, &b] {
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::write(repo.join("src/main.rs"), "fn main() {}\n").unwrap();
        if !make_repo(repo) {
            return;
        }
    }
    for (repo, subject) in [(&a, "in a"), (&b, "in b")] {
        git_in(repo, &["commit", "-q", "--allow-empty", "-m", subject]);
    }
    let mut app = app_with(&dir, false);
    app.config.repository_scan_depth = Some(1);
    app.config.git_enabled = Some(false);
    app.settings_toggle(Setting::GitModule);
    if git_unusable(&app) {
        return;
    }
    let dir = app.editor.root().unwrap().to_path_buf();
    let (a, b) = (dir.join("a"), dir.join("b"));
    assert_eq!(app.git.root.as_ref(), Some(&a));

    let settle = |app: &mut App, done: &dyn Fn(&App) -> bool| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < deadline && !done(app) {
            paint(app);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    let top = |app: &App, path: bool| log(app, path).commits.first().map(|c| c.subject.clone());

    app.git_file_history(&a.join("src/main.rs"));
    settle(&mut app, &|app| top(app, true).is_some());
    app.run_action(Action::GitShowLog);
    settle(&mut app, &|app| top(app, false).is_some());
    assert_eq!(top(&app, false).as_deref(), Some("in a"));
    app.git.log.filter.set_text("in");
    if let Some(view) = app.editor.active_mut().and_then(|d| d.log.as_deref_mut()) {
        view.query.text = "in".into();
    }

    // 在项目列表里换到 b：日志换成 b（默认全部分支并定位到 HEAD），筛选和选中项清空。
    app.git_switch_repository(1);
    settle(&mut app, &|app| top(app, false).as_deref() == Some("in b"));
    let main = log(&app, false);
    assert_eq!(main.root.as_ref(), Some(&b));
    assert_eq!(top(&app, false).as_deref(), Some("in b"));
    assert!(main.query.branches.is_empty());
    assert!(main.query.text.is_empty());
    // 选中的是 b 的 `HEAD`，不是之前在 a 里选中的。
    let head = main.details.as_ref().map(|d| d.oid.as_str());
    assert_eq!(head, main.commits.first().map(|c| c.oid.as_str()));
    assert_eq!(app.git.log.filter.text(), "");

    // 文件历史仍是 a 的，切到它时当前仓库跟回 a，日志也跟着换回来。
    assert_eq!(log(&app, true).root.as_ref(), Some(&a));
    let mut docs = app.editor.documents.iter();
    let history = docs.position(|d| d.log.as_deref().is_some_and(|v| v.query.path.is_some()));
    app.editor.active = history;
    app.git_follow_active();
    assert_eq!(app.git.root.as_ref(), Some(&a));
    settle(&mut app, &|app| top(app, false).as_deref() == Some("in a"));
    assert_eq!(log(&app, false).root.as_ref(), Some(&a));
    assert_eq!(top(&app, true).as_deref(), Some("first"));

    // 另一个仓库里同名文件的历史占用同一个标签时，换成那个文件的。
    app.git_switch_repository(1);
    app.git_file_history(&b.join("src/main.rs"));
    settle(&mut app, &|app| top(app, true).is_some());
    assert_eq!(log(&app, true).root.as_ref(), Some(&b));
    let count = app
        .editor
        .documents
        .iter()
        .filter(|d| d.log.is_some())
        .count();
    assert_eq!(count, 2);

    std::fs::remove_dir_all(&dir).unwrap();
}
/// 截图：每个主题各一张，左侧提交视图、右侧带语法高亮的 Rust 差异（三种改动齐全），
/// 光标与选区在右侧。
#[test]
#[ignore]
fn shoot_themes() {
    const BEFORE: &str = "use std::collections::HashMap;\n\n/// 按名字查用户的缓存。\n#[derive(Debug, Default)]\npub struct Cache {\n    users: HashMap<String, u32>,\n    hits: usize,\n}\n\nimpl Cache {\n    pub fn get(&mut self, name: &str) -> Option<u32> {\n        // 先查缓存\n        let id = self.users.get(name).copied();\n        if id.is_some() {\n            self.hits += 1;\n        }\n        id\n    }\n\n    pub fn clear(&mut self) {\n        self.users.clear();\n    }\n}\n";
    let after = BEFORE
        .replace(
            "hits: usize,\n",
            "hits: usize,\n    misses: usize,\n    limit: Option<usize>,\n",
        )
        .replace(
            "            self.hits += 1;\n",
            "            self.hits += 1;\n        } else {\n            self.misses += 1;\n",
        )
        .replace(
            "    pub fn clear(&mut self) {\n        self.users.clear();\n    }\n",
            "",
        );
    let themes = Themes::built_in();
    for dark in [false, true] {
        for theme in themes.list(dark) {
            let name = theme.id.as_ref();
            let dir = search_folder(&format!("theme-{name}"));
            std::fs::write(dir.join("src/main.rs"), BEFORE).unwrap();
            if !make_repo(&dir) {
                return;
            }
            std::fs::write(dir.join("src/main.rs"), &after).unwrap();
            std::fs::write(dir.join("src/new.rs"), "pub fn new() {}\n").unwrap();
            let mut app = app_with(&dir, dark);
            if dark {
                app.config.dark_theme = Some(name.to_owned());
            } else {
                app.config.light_theme = Some(name.to_owned());
            }
            app.set_theme(if dark {
                winit::window::Theme::Dark
            } else {
                winit::window::Theme::Light
            });
            app.config.git_enabled = Some(false);
            app.settings_toggle(Setting::GitModule);
            app.run_action(Action::ShowCommit);
            app.edit_field(|f| f.insert("缓存记下没命中的次数"));
            let main = app.editor.root().unwrap().join("src/main.rs");
            let index = app
                .git
                .status
                .as_ref()
                .unwrap()
                .entries
                .iter()
                .position(|e| e.path == main);
            paint(&mut app);
            app.press_commit(CommitTarget::File(index.unwrap()));
            // 在右侧双击选中一个词，光标位于右侧。
            paint(&mut app);
            let view = app.editor.active().unwrap().diff.as_deref().unwrap();
            let parts = app.diff_parts(view);
            let lh = app.fonts.line_height;
            let at = (
                parts.panes[RIGHT].text.x
                    + crate::app::diff::DIFF_TEXT_PAD
                    + app.metrics.cell * 13.3,
                parts.body.y + lh * 12.5,
            );
            double_click(&mut app, at);
            shoot(&mut app, &format!("theme-{name}"));
            // 文件视图加编辑区：文件树与代码并排。
            app.set_sidebar_view(crate::layout::SidebarView::Files);
            app.open_path(&dir.join("src/main.rs"));
            app.focus = Focus::Editor;
            shoot(&mut app, &format!("theme-{name}-editor"));
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// 切换目录：旧仓库的分支操作与写了一半的提交信息不带入新目录；旧仓库晚到的结果只在状态栏
/// 提示一句，不在当前目录打开差异，也不改动当前状态。
#[test]
fn switching_folders_leaves_the_old_repos_work_behind() {
    let Some((mut app, root)) = git_app("git-switch-away", false) else {
        return;
    };
    app.git.commit.message.set_text("写了一半");
    app.git.commit.amend = true;
    app.git.branch.running = Some("拉取".into());

    let other = search_folder("git-switch-target");
    app.open_path(&other);
    assert_ne!(app.git.root.as_deref(), Some(root.as_path()));
    assert!(app.git.branch.running.is_none());
    assert_eq!(app.git.commit.message.text(), "");
    assert!(!app.git.commit.amend);

    // 旧仓库的拉取完成：在状态栏说明在哪个目录完成；当前目录正在进行的操作不受影响。
    app.git.branch.running = Some("推送".into());
    app.pulled_in(&root);
    assert_eq!(app.git.branch.running.as_deref(), Some("推送"));
    let name = ecode_editor::display_name(&root).into_owned();
    assert_eq!(
        app.status.message.as_deref(),
        Some(format!("已在「{name}」中拉取").as_str())
    );
    // 旧仓库的差异晚到了：不开标签，也不提示。
    app.status.message = None;
    let tabs = app.editor.documents.len();
    app.diff_failed_in(&root, &root.join("src/main.rs"));
    assert_eq!(app.editor.documents.len(), tabs);
    assert!(app.status.message.is_none());

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&other);
}

/// 建一个放着多个仓库的目录：`a`、`group/b`、`group/deep/c`，打开它并等后台查找完成。
fn nested_repositories(name: &str) -> Option<(App, PathBuf)> {
    let dir = search_folder(name);
    for repo in ["a", "group/b", "group/deep/c"] {
        let repo = dir.join(repo);
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::write(repo.join("src/main.rs"), "fn main() {}\n").unwrap();
        if !make_repo(&repo) {
            return None;
        }
    }
    let mut app = app_with(&dir, false);
    app.config.git_enabled = Some(false);
    app.settings_toggle(Setting::GitModule);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while app.git.repositories.len() < 3 && std::time::Instant::now() < deadline {
        app.poll_git();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    Some((app, dir))
}

#[test]
fn drafts_stay_with_their_location() {
    let Some((mut app, dir)) = nested_repositories("git-location-drafts") else {
        return;
    };
    app.run_action(Action::ShowCommit);
    // 只显示当前仓库时各位置各有一份草稿。
    if app.commit_all_repositories() {
        app.toggle_all_repositories();
    }
    app.git.commit.message.set_text("a 的草稿");
    app.git_switch_repository(1);
    assert_eq!(app.git.commit.message.text(), "");
    app.git.commit.message.set_text("b 的草稿");
    app.git_switch_repository(0);
    assert_eq!(app.git.commit.message.text(), "a 的草稿");
    app.git_switch_repository(1);
    assert_eq!(app.git.commit.message.text(), "b 的草稿");
    // 显示全部仓库时各仓库一起提交，共用一条提交信息：换仓库时仍然留着。
    app.toggle_all_repositories();
    app.git_switch_repository(0);
    assert_eq!(app.git.commit.message.text(), "b 的草稿");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// 分支胶囊位于项目名右侧：窄侧栏时缩成只有图标的最小占位，悬停提示详情，点击从胶囊下方打开
/// 分支选择器；切换深浅色主题后仍然正常绘制。
#[test]
fn branch_capsule_sits_beside_the_project_and_opens_the_picker() {
    let Some((mut app, root)) = git_app("git-branch-capsule", false) else {
        return;
    };
    paint(&mut app);
    let branch = app.hits.branch.expect("分支胶囊");
    assert!(branch.x >= app.hits.project.right());
    assert!(branch.w <= 132.0 && branch.w >= 22.0);
    let sidebar = app.layout.sidebar;
    assert!(branch.right() <= sidebar.right(), "{branch:?} 应在侧栏内");

    let (cx, cy) = (branch.x + branch.w / 2.0, branch.y + branch.h / 2.0);
    app.on_mouse_move(cx, cy);
    paint(&mut app);
    assert_eq!(app.pointer.hover, crate::app::Hover::BranchName);
    click(&mut app, (cx, cy));
    assert!(app.overlays.picker.open);
    assert!(app.branch_picker_from(crate::app::GitAnchor::Sidebar));
    assert!(
        app.layout.picker.y >= branch.bottom(),
        "选择器应展开在胶囊下方"
    );

    // 再点一次分支胶囊：面板关闭，而不是关掉后马上重新展开。
    click(&mut app, (cx, cy));
    assert!(
        !app.overlays.picker.open,
        "再次点击左侧分支胶囊应关闭选择器"
    );

    // 关闭后再点仍能重新展开；关闭选择器，收窄侧栏：项目名和分支胶囊一起截短，仍保留
    // 各自的最小占位并留在侧栏内。
    paint(&mut app);
    click(&mut app, (cx, cy));
    assert!(
        app.overlays.picker.open && app.branch_picker_from(crate::app::GitAnchor::Sidebar),
        "关闭后再次点击应重新展开选择器"
    );
    app.close_picker();
    app.panels.sidebar.width = crate::theme::MIN_PANEL_WIDTH;
    paint(&mut app);
    let narrow = app.hits.branch.expect("窄侧栏仍保留分支胶囊的最小占位");
    assert!(
        narrow.w >= 22.0 - 0.5 && narrow.w <= branch.w + 0.5,
        "窄侧栏应截短分支胶囊：{narrow:?}"
    );
    assert!(narrow.right() <= app.layout.sidebar.right());
    assert!(app.hits.project.right() <= narrow.x);

    // 切换主题后胶囊仍按当前调色板绘制，位置不随配色变化。
    app.palette = std::sync::Arc::clone(&app.themes.list(true)[0].palette);
    paint(&mut app);
    let dark = app.hits.branch.expect("深色主题仍绘制分支胶囊");
    assert!((dark.x - narrow.x).abs() < 0.5 && (dark.w - narrow.w).abs() < 0.5);

    let _ = std::fs::remove_dir_all(&root);
}

/// 分支胶囊只出现在文件和提交视图：切换到搜索视图时隐藏，切回文件视图后恢复。
#[test]
fn branch_capsule_is_hidden_in_the_search_view() {
    let Some((mut app, root)) = git_app("git-branch-capsule-search", false) else {
        return;
    };
    paint(&mut app);
    let files = app.hits.branch.expect("文件视图应有分支胶囊");
    assert!(files.w > 0.0);

    app.set_sidebar_view(crate::layout::SidebarView::Search);
    paint(&mut app);
    assert!(app.hits.branch.is_none(), "搜索视图不应显示分支胶囊");
    assert!(app.hits.project.w > 0.0, "搜索视图仍显示项目按钮");

    app.set_sidebar_view(crate::layout::SidebarView::Files);
    paint(&mut app);
    assert!(app.hits.branch.is_some(), "切回文件视图后恢复分支胶囊");

    let _ = std::fs::remove_dir_all(&root);
}

/// 提交视图移到右侧视图区后，分支行上的分支按钮弹开的选择面板也要贴在右侧的分支行下方，
/// 不能还按左侧栏的位置展开。
#[test]
fn branch_picker_follows_the_commit_view_moved_to_the_right() {
    let Some((mut app, root)) = git_app("git-branch-picker-right", false) else {
        return;
    };
    paint(&mut app);
    app.show_commit();
    paint(&mut app);
    let commit = crate::app::AuxTab::Commit;
    app.move_view(
        commit,
        crate::app::workspace::aux_tabs::ViewPlacement::Right,
        None,
    );
    app.relayout();
    paint(&mut app);
    assert_eq!(app.active_right_view(), Some(commit));
    assert!(app.layout.right_sidebar.w > 0.0);

    let row = app.commit_parts().branch;
    assert!(
        row.x >= app.layout.right_sidebar.x - 0.5,
        "提交视图的分支行应在右侧视图区：{row:?}"
    );
    // 绘制右侧视图期间换入右侧几何后，提交视图的各部分也必须按右侧几何计算，
    // 不能覆盖到左侧栏上。
    let right = app.layout.right_sidebar;
    let drawn = app.with_right_sidebar_layout(|app| app.commit_parts());
    assert!(
        drawn.branch.x >= right.x - 0.5 && drawn.list.x >= right.x - 0.5,
        "绘制右侧提交视图时不应使用左侧栏几何：{:?}",
        drawn.branch
    );
    app.open_branch_picker(crate::app::GitAnchor::Branch);
    app.relayout();
    paint(&mut app);
    assert!(app.overlays.picker.open);
    let picker = app.layout.picker;
    assert!(
        picker.x >= app.layout.right_sidebar.x - 0.5,
        "选择面板应在右侧视图区展开：{picker:?}"
    );
    assert!(
        picker.x < app.layout.right_sidebar.right() + 0.5,
        "选择面板不应留在左侧栏：{picker:?}"
    );
    assert!(
        picker.y >= row.bottom(),
        "选择面板应在分支行下方：{picker:?}, {row:?}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

/// 提交视图的标题行只有一行：左边是分支按钮和同步控件，右边是刷新和「⋯」两个按钮；
/// 不再显示项目名上下文栏，列表紧接在标题行下面。
#[test]
fn the_commit_header_is_a_single_row_without_the_project_switcher() {
    let Some((mut app, root)) = git_app("git-commit-single-header", false) else {
        return;
    };
    paint(&mut app);
    app.show_commit();
    paint(&mut app);
    assert_eq!(
        app.hits.project,
        Rect::default(),
        "提交视图不再绘制项目名按钮"
    );
    assert!(
        app.hits.branch.is_none(),
        "提交视图不再绘制项目栏的分支胶囊"
    );

    let parts = app.commit_parts();
    assert_eq!(parts.tools.len(), 2);
    assert_eq!(parts.tools[0].1, CommitTarget::Refresh);
    assert_eq!(parts.tools[1].1, CommitTarget::More);
    assert!(
        parts.branch.y >= parts.header.y - 0.5
            && parts.branch.bottom() <= parts.header.bottom() + 0.5,
        "分支按钮和同步控件在标题行内：{:?} / {:?}",
        parts.branch,
        parts.header
    );
    assert!(
        parts.branch.right() <= parts.tools[0].0.x + 0.5,
        "分支区域不应盖到刷新按钮：{:?} / {:?}",
        parts.branch,
        parts.tools[0].0
    );
    assert!(
        parts.list.y >= parts.header.bottom() - 0.5,
        "改动列表紧接在标题行下面：{:?} / {:?}",
        parts.list,
        parts.header
    );

    app.open_branch_picker(crate::app::GitAnchor::Branch);
    app.relayout();
    paint(&mut app);
    assert!(app.overlays.picker.open);
    assert!(
        app.layout.picker.y >= parts.branch.bottom() - 0.5,
        "分支选择面板从标题行的分支按钮下面展开：{:?} / {:?}",
        app.layout.picker,
        parts.branch
    );

    let _ = std::fs::remove_dir_all(&root);
}

/// 提交视图移到右侧后，左侧文件视图的项目按钮和分支胶囊仍属于左侧，点击各自展开对应菜单或选择面板；
/// 绘制右侧提交视图不能清掉或覆盖它们的命中。
#[test]
fn left_files_view_controls_keep_their_menus_when_the_commit_view_moves_right() {
    let Some((mut app, root)) = git_app("git-left-files-right-commit", false) else {
        return;
    };
    paint(&mut app);
    app.show_commit();
    app.move_view(
        crate::app::AuxTab::Commit,
        crate::app::workspace::aux_tabs::ViewPlacement::Right,
        None,
    );
    app.show_files();
    app.relayout();
    paint(&mut app);
    assert!(
        app.layout.sidebar.w > 0.0,
        "左侧栏仍显示文件视图：{:?}",
        app.layout.sidebar
    );
    assert_eq!(
        app.left_active_view(),
        Some(crate::layout::SidebarView::Files)
    );
    assert_eq!(app.active_right_view(), Some(crate::app::AuxTab::Commit));

    let project = app.hits.project;
    assert!(
        project.w > 0.0 && project.right() <= app.layout.sidebar.right() + 0.5,
        "左侧文件视图的项目按钮应命中在左侧：{project:?}, sidebar={:?}",
        app.layout.sidebar
    );
    click(&mut app, (project.x + 4.0, project.y + 4.0));
    assert!(
        app.overlays.context_menu.is_some(),
        "点击左侧项目名应弹出项目菜单"
    );
    app.overlays.context_menu = None;
    paint(&mut app);
    let branch = app.hits.branch.expect("左侧文件视图的分支胶囊");
    assert!(
        branch.right() <= app.layout.sidebar.right() + 0.5,
        "左侧文件视图的分支胶囊应命中在左侧：{branch:?}, sidebar={:?}",
        app.layout.sidebar
    );

    let _ = std::fs::remove_dir_all(&root);
}
