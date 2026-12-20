//! 全局问题面板的界面状态与键盘操作：文本筛选、文件折叠、选中行与滚动位置。

use std::collections::HashSet;
use std::path::PathBuf;

use winit::keyboard::{Key, NamedKey};

use crate::app::lsp::{ProblemItem, problem_source_label};
use crate::app::{App, Focus};
use crate::field::TextField;

/// 问题面板中每一行（文件分组标题与诊断行）的高度（逻辑像素）。
pub(crate) const PROBLEM_ROW: f32 = 24.0;

/// 问题面板的界面状态。
pub(crate) struct ProblemsState {
    /// 顶部筛选输入框。
    pub(crate) filter: TextField,
    /// 已折叠的文件分组。
    pub(crate) collapsed: HashSet<PathBuf>,
    /// 键盘选中的条目：文件路径与该文件分组中的条目下标。
    pub(crate) selected: Option<(PathBuf, usize)>,
    /// 列表的竖直滚动位置（逻辑像素）。
    pub(crate) scroll: f32,
}

impl Default for ProblemsState {
    fn default() -> Self {
        Self {
            filter: TextField::default(),
            collapsed: HashSet::new(),
            selected: None,
            scroll: 0.0,
        }
    }
}

/// 问题面板中由鼠标点击的目标。
///
/// 分组与条目用当前问题快照中的下标表示，保持可复制，供悬停目标每帧比较。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemsTarget {
    /// 顶部筛选输入框。
    Filter,
    /// 文件分组标题行，参数为快照中的分组下标。
    Group(usize),
    /// 某文件中的一条问题，参数为分组下标与组内条目下标。
    Item(usize, usize),
    /// 列表空白处：点击后把焦点交给问题面板。
    Body,
}

/// 问题面板筛选后的可见行。
pub(crate) enum ProblemRow {
    /// 文件分组标题。
    Group,
    /// 该文件中的一条问题。
    Item(PathBuf, usize),
}

impl ProblemsState {
    /// 返回筛选后可见的分组条目：分组下标与匹配的条目下标。
    pub(crate) fn visible_groups(
        &self,
        snapshot: &crate::app::lsp::GlobalProblems,
    ) -> Vec<(usize, Vec<usize>)> {
        let query = self.filter.text().trim().to_lowercase();
        let mut out = Vec::new();
        for (group_index, group) in snapshot.groups.iter().enumerate() {
            let path_text = group.path.to_string_lossy().to_lowercase();
            let mut matching = Vec::new();
            for (index, item) in group.items.iter().enumerate() {
                if query.is_empty() || item_matches(item, &path_text, &query) {
                    matching.push(index);
                }
            }
            if !matching.is_empty() {
                out.push((group_index, matching));
            }
        }
        out
    }

    /// 把筛选结果展开为绘制和键盘导航使用的行。
    pub(crate) fn rows(&self, snapshot: &crate::app::lsp::GlobalProblems) -> Vec<ProblemRow> {
        let mut rows = Vec::new();
        for (group_index, items) in self.visible_groups(snapshot) {
            let path = &snapshot.groups[group_index].path;
            let collapsed = self.collapsed.contains(path);
            rows.push(ProblemRow::Group);
            if !collapsed {
                for index in items {
                    rows.push(ProblemRow::Item(path.clone(), index));
                }
            }
        }
        rows
    }
}

/// 诊断条目是否匹配筛选文本：消息、来源、编号与路径。
fn item_matches(item: &ProblemItem, path: &str, query: &str) -> bool {
    item.message.to_lowercase().contains(query)
        || item
            .origin
            .as_deref()
            .is_some_and(|o| o.to_lowercase().contains(query))
        || item
            .code
            .as_deref()
            .is_some_and(|c| c.to_lowercase().contains(query))
        || path.contains(query)
        || problem_source_label(item.origin.as_deref(), item.code.as_deref())
            .to_lowercase()
            .contains(query)
}

impl App {
    /// 切换文件分组的折叠状态。
    pub(in crate::app) fn toggle_problem_group(&mut self, path: &std::path::Path) {
        let path = path.to_path_buf();
        if !self.panels.problems.collapsed.remove(&path) {
            self.panels.problems.collapsed.insert(path);
        }
    }

    /// 点击问题面板中的目标。
    pub(in crate::app) fn click_problems(&mut self, target: &ProblemsTarget, x: f32, y: f32) {
        match target {
            ProblemsTarget::Filter => {
                self.set_focus(Focus::ProblemsFilter);
                self.click_field(x, y);
            }
            ProblemsTarget::Group(group) => {
                let path = self
                    .problems_snapshot()
                    .groups
                    .get(*group)
                    .map(|group| group.path.clone());
                if let Some(path) = path {
                    self.set_focus(Focus::Problems);
                    self.toggle_problem_group(&path);
                }
            }
            ProblemsTarget::Item(group, index) => {
                let path = self
                    .problems_snapshot()
                    .groups
                    .get(*group)
                    .map(|group| group.path.clone());
                if let Some(path) = path {
                    self.set_focus(Focus::Problems);
                    self.panels.problems.selected = Some((path.clone(), *index));
                    self.open_problem_item(&path, *index);
                }
            }
            ProblemsTarget::Body => {
                self.set_focus(Focus::Problems);
            }
        }
        self.request_redraw();
    }

    /// 打开问题条目所在的文件并跳到诊断位置。
    pub(in crate::app) fn open_problem_item(&mut self, path: &std::path::Path, index: usize) {
        let Some(item) = self
            .problems_snapshot()
            .groups
            .iter()
            .find(|group| group.path == path)
            .and_then(|group| group.items.get(index))
            .cloned()
        else {
            return;
        };
        let target = item.clone();
        self.open_lsp_path_then(path, item.source.clone(), move |app| {
            let Some(doc) = app.editor.active() else {
                return;
            };
            let Some(rope) = doc.text().rope() else {
                return;
            };
            let offset = target
                .offset
                .filter(|_| target.revision == Some(doc.revision))
                .or_else(|| target.encoding.offset(rope, target.position));
            if let Some(offset) = offset {
                let line = rope.char_to_line(offset);
                app.jump_to(line, offset - rope.line_to_char(line), 0);
            }
        });
    }

    /// 处理焦点在问题面板列表时的按键：上下跳过文件分组标题，只在诊断条目间移动。
    pub(in crate::app) fn on_key_problems(&mut self, key: &Key) {
        if matches!(key, Key::Named(NamedKey::Escape)) {
            self.set_focus(Focus::Editor);
            self.request_redraw();
            return;
        }
        let snapshot = self.problems_snapshot();
        let rows = self.panels.problems.rows(&snapshot);
        let items: Vec<(PathBuf, usize)> = rows
            .iter()
            .filter_map(|row| match row {
                ProblemRow::Item(path, index) => Some((path.clone(), *index)),
                ProblemRow::Group => None,
            })
            .collect();
        if items.is_empty() {
            return;
        }
        let current = self
            .panels
            .problems
            .selected
            .as_ref()
            .and_then(|selected| items.iter().position(|item| item == selected));
        let last = items.len() - 1;
        let stride = (self.problems_list_rect().h / PROBLEM_ROW).floor().max(1.0) as usize;
        let next = match key {
            Key::Named(NamedKey::ArrowDown) => Some(current.map_or(0, |i| (i + 1).min(last))),
            Key::Named(NamedKey::ArrowUp) => Some(current.map_or(last, |i| i.saturating_sub(1))),
            Key::Named(NamedKey::PageDown) => Some(current.map_or(0, |i| (i + stride).min(last))),
            Key::Named(NamedKey::PageUp) => Some(current.map_or(0, |i| i.saturating_sub(stride))),
            Key::Named(NamedKey::Home) => Some(0),
            Key::Named(NamedKey::End) => Some(last),
            Key::Named(NamedKey::Enter) => {
                if let Some((path, index)) = current.and_then(|i| items.get(i)).cloned() {
                    self.panels.problems.selected = Some((path.clone(), index));
                    self.open_problem_item(&path, index);
                }
                self.request_redraw();
                return;
            }
            _ => return,
        };
        let Some(at) = next else {
            return;
        };
        let Some((path, index)) = items.get(at).cloned() else {
            return;
        };
        self.panels.problems.selected = Some((path.clone(), index));
        // 把选中条目滚到可见范围：先找到它在包含文件标题的完整行中的位置。
        let row_at = rows
            .iter()
            .position(|row| matches!(row, ProblemRow::Item(p, i) if *p == path && *i == index))
            .unwrap_or(0);
        let row_h = PROBLEM_ROW;
        let list_h = self.problems_list_rect().h;
        let content = rows.len() as f32 * row_h;
        let max = (content - list_h).max(0.0);
        let top = row_at as f32 * row_h;
        if top < self.panels.problems.scroll {
            self.panels.problems.scroll = top;
        } else if top + row_h > self.panels.problems.scroll + list_h {
            self.panels.problems.scroll = (top + row_h - list_h).min(max);
        }
        self.panels.problems.scroll = self.panels.problems.scroll.clamp(0.0, max);
        self.request_redraw();
    }

    /// 问题面板当前筛选后的可见行。
    pub(crate) fn problems_rows(&self) -> Vec<ProblemRow> {
        let snapshot = self.problems_snapshot();
        self.panels.problems.rows(&snapshot)
    }

    /// 问题面板列表的最大滚动位置（逻辑像素）。
    pub(crate) fn problems_max_scroll(&self) -> f32 {
        let rows = self.problems_rows().len() as f32;
        let list = self.problems_list_rect();
        (rows * PROBLEM_ROW - list.h).max(0.0)
    }

    /// 问题面板顶部筛选输入框的位置。
    pub(crate) fn problems_filter_rect(&self) -> cpui_render::Rect {
        let dock = self.view_dock(crate::app::AuxTab::Problems);
        let content = self.dock_content_card(dock);
        let x = content.x + 8.0;
        let y = content.y + 6.0;
        let w = (content.w - 16.0).max(0.0);
        let h = 38.0_f32.min(content.h) - 12.0;
        cpui_render::Rect::new(x, y, w, h.max(0.0))
    }

    /// 问题面板列表区域（筛选项下方）。
    pub(crate) fn problems_list_rect(&self) -> cpui_render::Rect {
        let dock = self.view_dock(crate::app::AuxTab::Problems);
        let content = self.dock_content_card(dock);
        let filter_h = 38.0_f32.min(content.h);
        cpui_render::Rect::new(
            content.x,
            content.y + filter_h,
            content.w,
            (content.h - filter_h).max(0.0),
        )
    }
}

impl App {
    /// 问题面板模块是否已开启，默认为是。
    pub(crate) fn problems_module_enabled(&self) -> bool {
        self.config.problems_enabled.unwrap_or(true)
    }

    /// 直接打开全局问题面板（状态栏语言服务器项与命令都走这里）。
    pub(in crate::app) fn open_problems_panel(&mut self) {
        if !self.problems_module_enabled() {
            self.config.problems_enabled = Some(true);
            self.save_config();
        }
        self.show_aux_tab(crate::app::AuxTab::Problems);
    }

    /// 处理问题面板筛选输入框中的按键；其余按键交给输入框编辑。
    pub(in crate::app) fn on_key_problems_filter(
        &mut self,
        event: &winit::event::KeyEvent,
        base: &str,
        cmd: bool,
    ) {
        match &event.logical_key {
            Key::Named(NamedKey::Escape) => {
                self.set_focus(Focus::Editor);
                self.request_redraw();
            }
            Key::Named(NamedKey::ArrowDown | NamedKey::Enter) => {
                self.set_focus(Focus::Problems);
                self.request_redraw();
            }
            _ => self.on_key_field(event, base, cmd),
        }
    }
}
