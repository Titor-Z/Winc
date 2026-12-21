//! 全局问题面板的应用测试：分组、折叠、筛选、跳转、键盘导航、状态栏入口与测试视图停靠。

use ecode_lsp::{Diagnostic, Position, Range, Severity};
use winit::keyboard::{Key, NamedKey};

use super::*;
use crate::app::AuxTab;
use crate::app::workspace::aux_tabs::ViewPlacement;

/// 构造一条从 (`line`, `character`) 开始的诊断。
fn diag(
    severity: Severity,
    line: usize,
    character: usize,
    message: &str,
    code: Option<&str>,
) -> Diagnostic {
    Diagnostic {
        range: Range {
            start: Position { line, character },
            end: Position {
                line,
                character: character + 1,
            },
        },
        severity: Some(severity),
        code: code.map(str::to_owned),
        source: Some("test".into()),
        message: message.into(),
        tags: Default::default(),
    }
}

/// 给当前打开的文件设置插件诊断，并刷新诊断快照。
fn set_diags(app: &mut App, path: &Path, items: &[Diagnostic]) {
    const SOURCE: u64 = 0x6262;
    for doc in &mut app.editor.documents {
        if doc.path.as_deref() == Some(path) {
            doc.set_plugin_diagnostics(SOURCE, items);
        }
    }
    app.plugin_diagnostics_changed();
}

#[test]
fn problems_panel_groups_filters_collapses_and_jumps() {
    let dir = search_folder("problems-panel-basic");
    let a = dir.join("a.rs");
    let b = dir.join("sub/b.rs");
    std::fs::create_dir_all(b.parent().unwrap()).unwrap();
    std::fs::write(&a, "fn a() {\n    let x = 1;\n}\n").unwrap();
    std::fs::write(&b, "fn b() {\n   let y = 2;\n}\n").unwrap();
    let a = ecode_config::files::canonicalize(&a).unwrap();
    let b = ecode_config::files::canonicalize(&b).unwrap();

    let mut app = app_with(&dir, false);
    app.open_path(&a);
    app.open_path(&b);
    set_diags(
        &mut app,
        &a,
        &[
            diag(Severity::Error, 1, 4, "open error", Some("E01")),
            diag(Severity::Warning, 0, 0, "open warn", None),
            diag(Severity::Hint, 2, 0, "hint note", None),
        ],
    );
    set_diags(
        &mut app,
        &b,
        &[diag(Severity::Warning, 1, 3, "second warn", Some("W2"))],
    );

    let snapshot = app.problems_snapshot();
    assert_eq!(snapshot.groups.len(), 2);
    assert_eq!(snapshot.total, 4);
    assert_eq!((snapshot.errors, snapshot.warnings), (1, 2));
    assert_eq!(app.global_problem_counts(), (1, 2));
    assert_eq!(app.global_problem_total(), 4);

    app.open_status_menu(crate::app::StatusItem::Lsp);
    paint(&mut app);
    assert!(app.problems_shown());
    assert_eq!(app.active_bottom_view(), Some(AuxTab::Problems));
    assert_eq!(app.view_placement(AuxTab::Problems), ViewPlacement::Bottom);

    // 底部胶囊栏包含问题标签。
    let dock = app.bottom_dock();
    let tabs = app.dock_view_tabs(dock);
    assert!(tabs.iter().any(|(_, tab)| *tab == AuxTab::Problems));
    assert!(
        app.hits.panel_bar[dock.index()]
            .iter()
            .any(|(_, hit)| matches!(
                hit,
                crate::app::terminal::HeaderHit::AuxTab(AuxTab::Problems)
            ))
    );

    // 筛选框与各分组、条目都记录了命中范围。
    let targets: Vec<_> = app.hits.problems.iter().map(|(_, t)| *t).collect();
    assert!(targets.contains(&crate::app::ProblemsTarget::Filter));
    assert!(targets.contains(&crate::app::ProblemsTarget::Group(0)));
    assert!(targets.contains(&crate::app::ProblemsTarget::Item(0, 0)));
    assert!(targets.contains(&crate::app::ProblemsTarget::Item(1, 0)));

    // 点击顶部面板栏的筛选框：焦点进入筛选框，输入的文字能筛选列表。
    let filter_rect = app
        .hits
        .problems
        .iter()
        .find(|(_, t)| *t == crate::app::ProblemsTarget::Filter)
        .map(|(r, _)| *r)
        .unwrap();
    click(
        &mut app,
        (filter_rect.x + filter_rect.w / 2.0, filter_rect.y + filter_rect.h / 2.0),
    );
    assert_eq!(app.focus, crate::app::Focus::ProblemsFilter);
    app.focused_field().unwrap().insert("second");
    paint(&mut app);
    let visible = app.panels.problems.visible_groups(&app.problems_snapshot());
    assert_eq!(visible.len(), 1);
    assert_eq!(app.problems_snapshot().groups[visible[0].0].path, b);
    app.focused_field().unwrap().set_text("");
    paint(&mut app);

    // 点击第一个文件的分组标题折叠该组，再点一次展开。
    let group_rect = app
        .hits
        .problems
        .iter()
        .find(|(_, t)| *t == crate::app::ProblemsTarget::Group(0))
        .map(|(r, _)| *r)
        .unwrap();
    click(
        &mut app,
        (group_rect.x + 80.0, group_rect.y + group_rect.h / 2.0),
    );
    paint(&mut app);
    assert!(app.panels.problems.collapsed.contains(&a));
    assert_eq!(app.panels.problems.rows(&app.problems_snapshot()).len(), 3);
    let group_rect = app
        .hits
        .problems
        .iter()
        .find(|(_, t)| *t == crate::app::ProblemsTarget::Group(0))
        .map(|(r, _)| *r)
        .unwrap();
    click(
        &mut app,
        (group_rect.x + 80.0, group_rect.y + group_rect.h / 2.0),
    );
    paint(&mut app);
    assert!(!app.panels.problems.collapsed.contains(&a));
    assert_eq!(app.panels.problems.rows(&app.problems_snapshot()).len(), 6);

    // 文本筛选匹配消息、来源与路径，只留下命中的分组和条目。
    app.panels.problems.filter.set_text("second");
    paint(&mut app);
    let visible = app.panels.problems.visible_groups(&app.problems_snapshot());
    assert_eq!(visible.len(), 1);
    assert_eq!(app.problems_snapshot().groups[visible[0].0].path, b);
    assert_eq!(visible[0].1, vec![0]);
    app.panels.problems.filter.set_text("a.rs");
    let visible = app.panels.problems.visible_groups(&app.problems_snapshot());
    assert_eq!(visible.len(), 1);
    assert_eq!(app.problems_snapshot().groups[visible[0].0].path, a);
    app.panels.problems.filter.set_text("");
    paint(&mut app);

    // 已打开的文件：点击行直接跳到诊断的行列。
    let item_rect = app
        .hits
        .problems
        .iter()
        .find(|(_, t)| *t == crate::app::ProblemsTarget::Item(0, 1))
        .map(|(r, _)| *r)
        .unwrap();
    click(
        &mut app,
        (item_rect.x + 120.0, item_rect.y + item_rect.h / 2.0),
    );
    paint(&mut app);
    let doc = app.editor.active().unwrap();
    assert_eq!(doc.path.as_deref(), Some(a.as_path()));
    assert_eq!(doc.text().line_of(doc.selection.head), 1);
    assert_eq!(doc.selection.head, doc.text().line_start(1) + 4);

    // 未打开的文件：点击行先打开文件再跳转。
    app.open_problems_panel();
    paint(&mut app);
    let item_rect = app
        .hits
        .problems
        .iter()
        .find(|(_, t)| *t == crate::app::ProblemsTarget::Item(1, 0))
        .map(|(r, _)| *r)
        .unwrap();
    click(
        &mut app,
        (item_rect.x + 120.0, item_rect.y + item_rect.h / 2.0),
    );
    paint(&mut app);
    let doc = app.editor.active().unwrap();
    assert_eq!(doc.path.as_deref(), Some(b.as_path()));
    assert_eq!(doc.text().line_of(doc.selection.head), 1);
    assert_eq!(doc.selection.head, doc.text().line_start(1) + 3);

    // 键盘导航：上下在条目间移动，Enter 跳转，Esc 回到编辑区。
    app.open_problems_panel();
    app.panels.problems.selected = None;
    app.panels.problems.collapsed.clear();
    paint(&mut app);
    app.on_key_problems(&Key::Named(NamedKey::ArrowDown));
    let first = app.panels.problems.selected.clone().unwrap();
    app.on_key_problems(&Key::Named(NamedKey::ArrowDown));
    let second = app.panels.problems.selected.clone().unwrap();
    assert_ne!(first, second);
    app.on_key_problems(&Key::Named(NamedKey::Enter));
    paint(&mut app);
    assert_eq!(app.focus, Focus::Editor);
    app.open_problems_panel();
    app.on_key_problems(&Key::Named(NamedKey::Escape));
    assert_eq!(app.focus, Focus::Editor);

    // 问题面板不能移到左侧。
    app.move_view(AuxTab::Problems, ViewPlacement::Left, None);
    assert_ne!(app.view_placement(AuxTab::Problems), ViewPlacement::Left);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 未标明级别的诊断在问题面板按错误显示并计入总数，文件树摘要仍只统计明确的 Error / Warning。
#[test]
fn problems_count_unlabelled_severity_while_file_tree_ignores_it() {
    let dir = search_folder("problems-none-severity");
    let file = dir.join("bare.rs");
    std::fs::write(&file, "fn bare() {}\n").unwrap();
    let file = ecode_config::files::canonicalize(&file).unwrap();
    let mut app = app_with(&dir, false);
    app.open_path(&file);
    let mut item = diag(Severity::Error, 0, 0, "bare problem", None);
    item.severity = None;
    set_diags(&mut app, &file, &[item]);
    let snapshot = app.problems_snapshot();
    assert_eq!(snapshot.total, 1);
    assert_eq!(snapshot.errors, 1);
    assert_eq!(app.global_problem_counts(), (1, 0));
    assert!(app.file_diagnostics(&file).is_empty());
    assert_eq!(app.tree_diagnostic_severity(&file), None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 设置 → 模块中的两个开关默认开启；问题面板默认展开在底部，关闭开关移除视图，再开启
/// 立即重新打开。
#[test]
fn problems_and_git_history_modules_toggle_panels() {
    let dir = search_folder("problems-module-toggle");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    assert!(app.problems_module_enabled());
    assert!(app.git_history_module_enabled());
    let modules = crate::layout::SettingsPage::Modules
        .sections(&crate::layout::Listed::default())
        .into_iter()
        .flat_map(|section| section.items)
        .collect::<Vec<_>>();
    assert!(modules.contains(&Setting::ProblemsModule));
    assert!(modules.contains(&Setting::GitHistoryModule));
    assert!(app.problems_shown(), "默认开启时问题面板应展开在底部");
    assert!(
        app.aux_tabs_in(app.bottom_dock())
            .contains(&AuxTab::Problems),
        "底部视图应有问题胶囊"
    );

    app.settings_toggle(Setting::ProblemsModule);
    paint(&mut app);
    assert!(!app.problems_module_enabled());
    assert!(!app.problems_shown());
    assert!(
        !app.aux_tabs_in(app.bottom_dock())
            .contains(&AuxTab::Problems),
        "关闭模块后问题胶囊应移除"
    );
    assert_eq!(app.focus, Focus::Editor);

    app.settings_toggle(Setting::ProblemsModule);
    paint(&mut app);
    assert!(app.problems_module_enabled());
    assert!(app.problems_shown());
    assert_eq!(app.active_bottom_view(), Some(AuxTab::Problems));
    let _ = std::fs::remove_dir_all(&dir);
}
