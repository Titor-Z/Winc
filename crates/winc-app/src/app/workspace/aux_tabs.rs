//! 工作区视图的停靠：左侧栏（文件、搜索、Git 提交）、文件树下的大纲，以及右侧统一视图区
//! （文件、搜索、Git、大纲、结果标签和终端）。
//!
//! 右侧视图区与终端共用同一个停靠面板和顶部标签栏；视图以顶部胶囊标签排列，可以拖到左侧，
//! 再拖回右侧。终端标签仍是终端自己的标签，与视图标签排在同一行。大纲默认在文件树下方，
//! 拖到右侧后成为普通视图标签，拖回左侧时回到文件树下方。

mod session;

use super::search_dialog::ResultTab;
use super::*;
use cpui_render::Rect;

use crate::app::terminal::{DEFAULT_HEIGHT, Dock};
use crate::layout::{SEGMENT_H, SEGMENT_SPACING, SEGMENT_W, SidebarView};

/// 视图可以停靠的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewPlacement {
    /// 左侧栏的胶囊标签组（文件、搜索、Git）。
    Left,
    /// 右侧统一停靠栏。
    Right,
    /// 底部统一停靠栏。
    Bottom,
    /// 文件树下方（只有大纲）。
    FilesBottom,
}

/// 拖动的视图松开后放到哪里。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuxDrop {
    /// 放到目标位置的第 `at` 个视图之前。
    Place(ViewPlacement, usize),
}

/// 编辑区边上接住拖动的视图的一条的宽度（逻辑像素）：右侧视图区收着时拖到这里打开它。
const DROP_EDGE: f32 = 96.0;

/// 右侧停靠栏上的一个视图标签。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuxTab {
    /// 文件树。
    Files,
    /// 全局搜索面板。
    Search,
    /// Git 的提交视图。
    Commit,
    /// 大纲。
    Outline,
    /// 结果标签，见 [`ResultTab`]。
    Result(ResultTab),
    /// Git 历史（日志和文件历史）。
    GitHistory,
    /// 全局问题面板。
    Problems,
}

impl AuxTab {
    /// 对应的左侧视图；大纲和结果标签没有对应的左侧胶囊。
    pub(crate) fn sidebar_view(self) -> Option<SidebarView> {
        match self {
            AuxTab::Files => Some(SidebarView::Files),
            AuxTab::Search => Some(SidebarView::Search),
            AuxTab::Commit => Some(SidebarView::Commit),
            AuxTab::GitHistory => Some(SidebarView::GitHistory),
            AuxTab::Outline | AuxTab::Result(_) | AuxTab::Problems => None,
        }
    }

    /// 作为侧栏内容绘制的视图；Git 历史是独立渲染的视图，不走文件树/搜索/提交的侧栏路径。
    pub(crate) fn sidebar_content_view(self) -> Option<SidebarView> {
        match self {
            AuxTab::GitHistory | AuxTab::Problems => None,
            _ => self.sidebar_view(),
        }
    }

    /// 左侧视图对应的标签。
    pub(crate) fn from_sidebar(view: SidebarView) -> Self {
        match view {
            SidebarView::Files => AuxTab::Files,
            SidebarView::Search => AuxTab::Search,
            SidebarView::Commit => AuxTab::Commit,
            SidebarView::GitHistory => AuxTab::GitHistory,
        }
    }
}

impl App {
    /// 右侧视图区所在的停靠面板（编辑区右边的那一个）。
    pub(crate) fn right_dock(&self) -> Dock {
        if self.terminal_right() {
            Dock::Primary
        } else {
            Dock::Other
        }
    }

    /// 底部视图区所在的停靠面板（另一个 dock）。
    pub(crate) fn bottom_dock(&self) -> Dock {
        self.right_dock().opposite()
    }

    /// 视图是否在某个停靠栏（右侧或底部）中。
    pub(crate) fn in_dock_view(&self, tab: AuxTab) -> bool {
        matches!(
            self.view_placement(tab),
            ViewPlacement::Right | ViewPlacement::Bottom
        )
    }

    /// 在某个停靠栏中显示的视图列表。
    fn stored_views_in(&self, dock: Dock) -> &[AuxTab] {
        if dock == self.right_dock() {
            &self.panels.views.right
        } else {
            &self.panels.views.bottom
        }
    }

    /// 左侧栏的视图列表，按顺序。Git 仓库出现时「提交」自动加在末尾，移到停靠栏后不再出现在
    /// 左侧。
    pub(crate) fn left_views(&self) -> Vec<SidebarView> {
        let right = &self.panels.views.right;
        let bottom = &self.panels.views.bottom;
        let mut views: Vec<SidebarView> = (self.panels.sidebar.views.iter().copied())
            .filter(|view| {
                let tab = AuxTab::from_sidebar(*view);
                !right.contains(&tab) && !bottom.contains(&tab)
            })
            .filter(|view| *view != SidebarView::Commit || self.git.root.is_some())
            .filter(|view| {
                *view != SidebarView::GitHistory || (self.git_enabled() && self.git.root.is_some())
            })
            .collect();
        if self.git.root.is_some()
            && !views.contains(&SidebarView::Commit)
            && !right.contains(&AuxTab::Commit)
            && !bottom.contains(&AuxTab::Commit)
        {
            views.push(SidebarView::Commit);
        }
        views
    }

    /// 左侧栏当前实际显示的视图；左侧没有视图时为 `None`。
    pub(crate) fn left_active_view(&self) -> Option<SidebarView> {
        let views = self.left_views();
        views
            .contains(&self.panels.sidebar.view)
            .then_some(self.panels.sidebar.view)
            .or_else(|| views.first().copied())
    }

    /// 当前 `layout` 的左侧栏字段对应的视图：临时换入右侧或底部几何时是对应区域的视图。
    pub(crate) fn active_sidebar_view(&self) -> Option<SidebarView> {
        if self.layout.sidebar_is_right {
            self.active_right_view().and_then(AuxTab::sidebar_view)
        } else if self.layout.sidebar_is_bottom {
            self.active_bottom_view().and_then(AuxTab::sidebar_view)
        } else {
            self.left_active_view()
        }
    }

    /// 视图当前是否可用（Git 提交需要仓库，结果标签需要仍然开着）。
    pub(crate) fn view_available(&self, tab: AuxTab) -> bool {
        match tab {
            AuxTab::Files | AuxTab::Search => true,
            AuxTab::Commit => self.git.root.is_some(),
            AuxTab::Outline => self.config.outline != Some(false),
            AuxTab::Result(tab) => self.result_tabs().contains(&tab),
            AuxTab::GitHistory => {
                self.git_enabled() && self.git_history_module_enabled() && self.git.root.is_some()
            }
            AuxTab::Problems => self.problems_module_enabled(),
        }
    }

    /// 右侧视图列表，按顺序；还没有加入顺序表的新结果标签自动补在末尾。
    pub(crate) fn right_views(&self) -> Vec<AuxTab> {
        let mut views: Vec<AuxTab> = (self.panels.views.right.iter().copied())
            .filter(|&tab| self.view_available(tab))
            .collect();
        for tab in self.result_tabs() {
            let tab = AuxTab::Result(tab);
            if !views.contains(&tab) && !self.panels.views.bottom.contains(&tab) {
                views.push(tab);
            }
        }
        views
    }

    /// 底部视图列表，按顺序；还没有加入顺序表的新结果标签自动补在末尾。
    pub(crate) fn bottom_views(&self) -> Vec<AuxTab> {
        let mut views: Vec<AuxTab> = (self.panels.views.bottom.iter().copied())
            .filter(|&tab| self.view_available(tab))
            .collect();
        for tab in self.result_tabs() {
            let tab = AuxTab::Result(tab);
            if !views.contains(&tab) && !self.panels.views.right.contains(&tab) {
                views.push(tab);
            }
        }
        // 模块开启时把 Git 历史和问题面板默认补在底部末尾，顺序为 Git 历史、问题。
        for tab in [AuxTab::GitHistory, AuxTab::Problems] {
            let in_sidebar = tab == AuxTab::GitHistory
                && self.panels.sidebar.views.contains(&SidebarView::GitHistory);
            if self.view_available(tab)
                && !views.contains(&tab)
                && !self.panels.views.right.contains(&tab)
                && !in_sidebar
            {
                views.push(tab);
            }
        }
        views
    }

    /// 视图当前在哪一侧。
    pub(crate) fn view_placement(&self, tab: AuxTab) -> ViewPlacement {
        if self.panels.views.bottom.contains(&tab) {
            return ViewPlacement::Bottom;
        }
        if self.panels.views.right.contains(&tab) {
            return ViewPlacement::Right;
        }
        match tab {
            AuxTab::Outline => ViewPlacement::FilesBottom,
            AuxTab::Result(_) => ViewPlacement::Right,
            AuxTab::Problems => ViewPlacement::Bottom,
            AuxTab::GitHistory => {
                if self.panels.sidebar.views.contains(&SidebarView::GitHistory) {
                    ViewPlacement::Left
                } else {
                    ViewPlacement::Bottom
                }
            }
            _ => ViewPlacement::Left,
        }
    }

    /// 视图所在的停靠栏；左侧视图返回默认的右侧停靠栏（仅作兼容）。
    pub(crate) fn view_dock(&self, tab: AuxTab) -> Dock {
        match self.view_placement(tab) {
            ViewPlacement::Bottom => self.bottom_dock(),
            _ => self.right_dock(),
        }
    }

    /// 大纲在右侧辅助栏中（而不是文件树下）。只由停靠状态决定，不再读取旧配置。
    pub(crate) fn outline_docked(&self) -> bool {
        self.config.outline != Some(false) && self.in_dock_view(AuxTab::Outline)
    }

    /// 结果标签 `tab` 是否在右侧（结果标签现在都在右侧统一视图区）。
    pub(crate) fn result_tab_right(&self, _tab: ResultTab) -> bool {
        true
    }

    /// 辅助标签 `tab` 是否在右侧。
    pub(crate) fn aux_tab_right(&self, tab: AuxTab) -> bool {
        self.view_placement(tab) == ViewPlacement::Right
    }

    /// 辅助标签 `tab` 所在的停靠面板；左侧视图返回右侧停靠栏（仅作兼容）。
    pub(crate) fn aux_tab_dock(&self, tab: AuxTab) -> Dock {
        self.view_dock(tab)
    }

    /// 右侧视图区正在显示的视图；显示终端或空白时返回 `None`。
    pub(crate) fn active_right_view(&self) -> Option<AuxTab> {
        self.active_aux_tab_in(self.right_dock())
    }

    /// 底部视图区正在显示的视图；显示终端或空白时返回 `None`。
    pub(crate) fn active_bottom_view(&self) -> Option<AuxTab> {
        self.active_aux_tab_in(self.bottom_dock())
    }

    /// 停靠栏 `dock` 中正在显示的视图（不论面板是否展开）。
    pub(crate) fn active_aux_tab_in(&self, dock: Dock) -> Option<AuxTab> {
        let active = if dock == self.right_dock() {
            self.panels.views.active
        } else {
            self.panels.views.bottom_active
        }?;
        let views = self.aux_tabs_in(dock);
        views.contains(&active).then_some(active)
    }

    /// 面板 `dock` 中的视图标签，按顺序。
    pub(crate) fn aux_tabs_in(&self, dock: Dock) -> Vec<AuxTab> {
        if dock == self.right_dock() {
            self.right_views()
        } else {
            self.bottom_views()
        }
    }

    /// 面板 `dock` 中有没有视图标签。
    ///
    /// 默认补在底部末尾、尚未打开过的问题视图不算：只有终端时关闭最后一个终端仍按原样折叠底部，
    /// 用户点开问题面板后才算底部的一个显示中的视图。
    pub(crate) fn has_aux_tabs_in(&self, dock: Dock) -> bool {
        let stored = self.stored_views_in(dock);
        self.aux_tabs_in(dock)
            .iter()
            .any(|tab| *tab != AuxTab::Problems || stored.contains(tab))
    }

    /// 大纲的标签正在显示。
    pub(crate) fn outline_tab_shown(&self) -> bool {
        self.active_right_view() == Some(AuxTab::Outline)
            && self.terminal.dock_visible(self.right_dock())
            || self.active_bottom_view() == Some(AuxTab::Outline)
                && self.terminal.dock_visible(self.bottom_dock())
    }

    /// 全局问题面板正在显示。
    pub(crate) fn problems_shown(&self) -> bool {
        let dock = self.view_dock(AuxTab::Problems);
        self.shown_aux_tab_in(dock) == Some(AuxTab::Problems)
    }

    /// 面板 `dock` 正在显示的视图；显示的是终端或空白时为 `None`。
    pub(crate) fn shown_aux_tab_in(&self, dock: Dock) -> Option<AuxTab> {
        let active = self.active_aux_tab_in(dock)?;
        self.terminal.dock_visible(dock).then_some(active)
    }

    /// 第 `group` 栏放着视图：它是所在面板的第一栏，面板中有视图。
    pub(crate) fn aux_tab_group(&self, group: usize) -> bool {
        let dock = self.terminal.group_dock(group);
        self.terminal.dock_groups(dock).next() == Some(group) && self.dock_capsule_group(dock)
    }

    /// 面板 `dock` 是否有顶部面板栏（视图胶囊和动态工具栏）。
    ///
    /// 底部视图区始终是面板：即使没有终端标签也保留面板栏和「终端」胶囊。右侧视图区有视图
    /// 标签时才有面板栏。
    pub(crate) fn dock_has_panel_bar(&self, dock: Dock) -> bool {
        dock == self.bottom_dock() || self.has_aux_tabs_in(dock)
    }

    /// 面板 `dock` 是否显示顶部胶囊组。
    pub(crate) fn dock_capsule_group(&self, dock: Dock) -> bool {
        self.dock_has_panel_bar(dock)
    }

    /// 底部面板是否显示「终端」胶囊。
    ///
    /// 终端功能开着且终端视图没有被整体移进编辑区时始终显示：关闭最后一个终端标签后胶囊
    /// 仍然在，底部仍是一个可重新打开终端的独立面板。
    pub(crate) fn terminal_capsule_shown(&self, dock: Dock) -> bool {
        if dock == self.bottom_dock() {
            self.terminal_enabled() && !self.terminal.panel_hidden_to_editor
        } else {
            self.terminal.dock_has_tabs(dock)
        }
    }

    /// 面板栏的高度：有面板栏时与标签栏相同，没有时为 0。
    pub(crate) fn dock_bar_height(&self, dock: Dock) -> f32 {
        let card = self.terminal_dock_card(dock);
        if self.dock_has_panel_bar(dock) {
            crate::app::terminal::header_height(card)
        } else {
            0.0
        }
    }

    /// 面板栏以下的终端/视图内容区域。
    pub(crate) fn dock_content_card(&self, dock: Dock) -> Rect {
        let card = self.terminal_dock_card(dock);
        let bar = self.dock_bar_height(dock);
        if bar <= 0.0 {
            return card;
        }
        Rect::new(card.x, card.y + bar, card.w, (card.h - bar).max(0.0))
    }

    /// 第 `group` 栏正在显示视图（而不是终端）。
    pub(crate) fn aux_tab_shown_in_group(&self, group: usize) -> bool {
        let dock = self.terminal.group_dock(group);
        self.aux_tab_group(group) && self.shown_aux_tab_in(dock).is_some()
    }

    /// 面板 `dock` 改为显示终端：其中的视图不再显示。
    pub(in crate::app) fn hide_aux_tab(&mut self, dock: Dock) {
        if dock == self.right_dock() {
            self.panels.views.active = None;
        } else {
            self.panels.views.bottom_active = None;
        }
    }

    /// 打开面板 `dock`，换到放视图标签的第一栏（没有栏时建一个空栏）。
    pub(in crate::app) fn reveal_aux_panel(&mut self, dock: Dock) {
        self.reveal_terminal_dock(dock);
        let group = self.ensure_terminal_dock_group(dock);
        self.focus_terminal_group(group);
        if !self.terminal.dock(dock).open {
            self.set_dock_open(dock, true);
        }
        if self.terminal.height <= 0.0 {
            self.terminal.height = DEFAULT_HEIGHT;
        }
    }

    /// 把视图 `tab` 加入它所在停靠栏的顺序表（如果还没有）。
    fn remember_dock_view(&mut self, tab: AuxTab) {
        match self.view_placement(tab) {
            ViewPlacement::Bottom => {
                if !self.panels.views.bottom.contains(&tab) {
                    self.panels.views.bottom.push(tab);
                }
            }
            _ => {
                if !self.panels.views.right.contains(&tab) {
                    self.panels.views.right.push(tab);
                }
            }
        }
    }

    /// 右侧显示结果标签 `tab` 时，把列表切换到对应的内容。
    fn prepare_result_view(&mut self, tab: ResultTab) {
        match tab {
            None => self.list_results(),
            Some(kind) => {
                if self.search_dialog.open {
                    self.close_search_dialog();
                }
                self.list_pinned(kind);
            }
        }
    }

    /// 视图 `tab` 的焦点区域。
    fn view_focus(&self, tab: AuxTab) -> Focus {
        match tab {
            AuxTab::Files => Focus::Tree,
            AuxTab::Search => Focus::GlobalQuery,
            AuxTab::Commit => self.commit_view_focus(),
            AuxTab::Outline => Focus::Outline,
            AuxTab::Result(_) => Focus::SearchDock,
            AuxTab::GitHistory => Focus::GitPanel,
            AuxTab::Problems => Focus::Problems,
        }
    }

    /// 在视图所在区域中显示视图 `tab`。
    pub(in crate::app) fn show_aux_tab(&mut self, tab: AuxTab) {
        if !self.in_dock_view(tab) {
            match tab {
                AuxTab::Files | AuxTab::Search | AuxTab::Commit => {
                    if let Some(view) = tab.sidebar_view() {
                        self.set_sidebar_view(view);
                        if !self.panels.sidebar.visible {
                            self.set_sidebar(true);
                        }
                        self.set_focus(self.view_focus(tab));
                        self.request_redraw();
                        return;
                    }
                }
                AuxTab::Outline => {
                    self.move_view(AuxTab::Outline, ViewPlacement::FilesBottom, None);
                    return;
                }
                _ => return,
            }
        }
        let dock = self.view_dock(tab);
        self.remember_dock_view(tab);
        match tab {
            AuxTab::Outline => {
                self.show_outline_tab();
            }
            AuxTab::Result(result) => {
                self.set_dock_active(dock, Some(tab));
                self.prepare_result_view(result);
                self.reveal_aux_panel(dock);
                self.set_focus(Focus::SearchDock);
                self.relayout();
                let selected = self.search_dialog.selected;
                self.search_dialog_select(selected);
                self.request_redraw();
            }
            AuxTab::Files
            | AuxTab::Search
            | AuxTab::Commit
            | AuxTab::GitHistory
            | AuxTab::Problems => {
                self.set_dock_active(dock, Some(tab));
                if tab == AuxTab::Search {
                    self.sync_search_history_fields();
                }
                if tab == AuxTab::GitHistory {
                    self.git_history_opened();
                }
                self.reveal_aux_panel(dock);
                if tab == AuxTab::GitHistory {
                    self.set_focus(Focus::GitPanel);
                } else {
                    self.set_focus(self.view_focus(tab));
                }
                self.ime.field_preedit.clear();
                self.relayout();
                self.reset_blink();
                self.request_redraw();
            }
        }
    }

    /// 设置停靠栏 `dock` 当前显示的视图。
    pub(in crate::app) fn set_dock_active(&mut self, dock: Dock, tab: Option<AuxTab>) {
        if dock == self.right_dock() {
            self.panels.views.active = tab;
        } else {
            self.panels.views.bottom_active = tab;
        }
    }

    /// 在辅助栏中显示大纲的标签，焦点交给大纲。
    pub(in crate::app) fn show_outline_tab(&mut self) {
        if !self.outline_docked() {
            return;
        }
        let dock = self.view_dock(AuxTab::Outline);
        self.set_dock_active(dock, Some(AuxTab::Outline));
        self.reveal_aux_panel(dock);
        self.set_focus(Focus::Outline);
        self.panels.outline.selected = None;
        self.relayout();
        self.sync_outline(std::time::Instant::now());
        self.request_redraw();
    }

    /// 关闭辅助标签 `tab`：大纲放回文件树下方，结果标签关掉。
    pub(in crate::app) fn close_aux_tab(&mut self, tab: AuxTab) {
        match tab {
            AuxTab::Outline => self.move_view(AuxTab::Outline, ViewPlacement::FilesBottom, None),
            AuxTab::Result(tab) => self.close_result_tab(tab),
            AuxTab::GitHistory => {
                let dock = self.view_dock(AuxTab::GitHistory);
                self.set_dock_active(dock, None);
                self.git_hide_history_panel();
            }
            _ => {}
        }
    }

    /// 兼容旧调用：把大纲移到某个位置。`sidebar` 放回文件树下方，其余移到右侧。
    pub(in crate::app) fn set_outline_position(&mut self, position: winc_config::OutlinePosition) {
        use winc_config::OutlinePosition;
        let target = if position == OutlinePosition::Sidebar {
            ViewPlacement::FilesBottom
        } else {
            ViewPlacement::Right
        };
        self.move_view(AuxTab::Outline, target, None);
    }

    /// 把视图移到 `target`，`index` 是目标胶囊组中的位置（`None` 为末尾）。
    pub(in crate::app) fn move_view(
        &mut self,
        tab: AuxTab,
        target: ViewPlacement,
        index: Option<usize>,
    ) {
        if !self.view_available(tab) {
            return;
        }
        let from = self.view_placement(tab);
        if from == target {
            // 同一区域里调整顺序。
        }
        match target {
            ViewPlacement::Right | ViewPlacement::Bottom => {
                self.move_view_to_dock(tab, target, index);
            }
            ViewPlacement::Left | ViewPlacement::FilesBottom => {
                if !matches!(
                    tab,
                    AuxTab::Outline
                        | AuxTab::Files
                        | AuxTab::Search
                        | AuxTab::Commit
                        | AuxTab::GitHistory
                ) {
                    return;
                }
                self.move_view_to_left(tab, target, index, from);
            }
        }
        self.finish_name_input();
        self.relayout();
        self.remember_session();
        self.request_redraw();
    }

    fn dock_index(&self, dock: Dock) -> usize {
        if dock == self.right_dock() { 0 } else { 1 }
    }

    fn move_view_to_dock(&mut self, tab: AuxTab, target: ViewPlacement, index: Option<usize>) {
        let from = self.view_placement(tab);
        let target_dock = match target {
            ViewPlacement::Bottom => self.bottom_dock(),
            _ => self.right_dock(),
        };
        let source_dock = match from {
            ViewPlacement::Right => Some(self.right_dock()),
            ViewPlacement::Bottom => Some(self.bottom_dock()),
            _ => None,
        };
        let was_active_source = source_dock.is_some_and(|dock| {
            if dock == self.right_dock() {
                self.panels.views.active == Some(tab)
            } else {
                self.panels.views.bottom_active == Some(tab)
            }
        });
        let was_active_target = if target_dock == self.right_dock() {
            self.panels.views.active == Some(tab)
        } else {
            self.panels.views.bottom_active == Some(tab)
        };
        let had_focus =
            self.focus == self.view_focus(tab) || was_active_source || was_active_target;
        let focus = self.focus;
        let old_right = self.panels.views.right.clone();
        let old_bottom = self.panels.views.bottom.clone();
        let old_index = if target_dock == self.right_dock() {
            old_right.iter().position(|&t| t == tab)
        } else {
            old_bottom.iter().position(|&t| t == tab)
        };
        // 从两侧列表里移除，再插入目标列表。
        self.panels.views.right.retain(|t| *t != tab);
        self.panels.views.bottom.retain(|t| *t != tab);
        let target_list = if target_dock == self.right_dock() {
            &mut self.panels.views.right
        } else {
            &mut self.panels.views.bottom
        };
        let mut at = index.unwrap_or(target_list.len());
        if from == target && old_index.is_some_and(|old| old < at) {
            at = at.saturating_sub(1);
        }
        let at = at.min(target_list.len());
        target_list.insert(at, tab);
        if let AuxTab::Result(result) = tab {
            self.prepare_result_view(result);
        }
        self.set_dock_active(target_dock, Some(tab));
        if let Some(source) = source_dock
            && source != target_dock
            && was_active_source
        {
            let next = self.aux_tabs_in(source).last().copied();
            self.set_dock_active(source, next);
            if let Some(AuxTab::Result(result)) = next {
                self.prepare_result_view(result);
            }
        }
        if target == ViewPlacement::Bottom || (target == ViewPlacement::Right) {
            self.reveal_aux_panel(target_dock);
        }
        if let Some(source) = source_dock
            && source != target_dock
        {
            self.leave_dock(source);
        }
        if tab == AuxTab::GitHistory {
            // Git 历史移入停靠栏后不再作为左侧视图存在，避免左侧树和日志同时绘制。
            self.panels
                .sidebar
                .views
                .retain(|view| *view != SidebarView::GitHistory);
            self.git_history_opened();
        }
        let left = self.left_views();
        if !left.contains(&self.panels.sidebar.view)
            && let Some(&next) = left.last()
        {
            self.panels.sidebar.view = next;
        }
        if had_focus || self.focus == Focus::Editor {
            self.set_focus(self.view_focus(tab));
        } else {
            let _ = focus;
        }
    }

    fn move_view_to_left(
        &mut self,
        tab: AuxTab,
        target: ViewPlacement,
        index: Option<usize>,
        from: ViewPlacement,
    ) {
        let was_active = if from == ViewPlacement::Right {
            self.panels.views.active == Some(tab)
        } else if from == ViewPlacement::Bottom {
            self.panels.views.bottom_active == Some(tab)
        } else {
            false
        };
        let had_focus = self.focus == self.view_focus(tab) || was_active;
        let focus = self.focus;
        let right_index = self.panels.views.right.iter().position(|t| *t == tab);
        let bottom_index = self.panels.views.bottom.iter().position(|t| *t == tab);
        let left_before = self.left_views();
        let left_index = tab
            .sidebar_view()
            .and_then(|sv| left_before.iter().position(|&v| v == sv));
        let source_dock = match from {
            ViewPlacement::Right => Some(self.right_dock()),
            ViewPlacement::Bottom => Some(self.bottom_dock()),
            _ => None,
        };
        let _ = (right_index, bottom_index);
        self.panels.views.right.retain(|t| *t != tab);
        self.panels.views.bottom.retain(|t| *t != tab);
        if let Some(view) = tab.sidebar_view() {
            self.panels.sidebar.views.retain(|v| *v != view);
            let mut at = index.unwrap_or(self.panels.sidebar.views.len());
            if from == ViewPlacement::Left && left_index.is_some_and(|old| old < at) {
                at = at.saturating_sub(1);
            }
            let at = at.min(self.panels.sidebar.views.len());
            self.panels.sidebar.views.insert(at, view);
            if target == ViewPlacement::Left {
                self.panels.sidebar.view = view;
                if !self.panels.sidebar.visible {
                    self.set_sidebar(true);
                }
            }
        } else if tab == AuxTab::Outline && target == ViewPlacement::FilesBottom {
            // 大纲在文件树下方，不进入停靠顺序表。
        }
        if let Some(dock) = source_dock {
            if was_active {
                let next = self.aux_tabs_in(dock).last().copied();
                self.set_dock_active(dock, next);
                if let Some(AuxTab::Result(result)) = next {
                    self.prepare_result_view(result);
                }
            }
            if dock != self.right_dock()
                && !self.terminal.dock_has_tabs(dock)
                && !self.has_aux_tabs_in(dock)
            {
                self.set_dock_open(dock, false);
            }
        }
        let left = self.left_views();
        if !left.contains(&self.panels.sidebar.view)
            && let Some(&next) = left.last()
        {
            self.panels.sidebar.view = next;
        }
        if had_focus && self.focus != Focus::Editor {
            if target == ViewPlacement::Left {
                if let Some(view) = tab.sidebar_view() {
                    self.set_focus(self.view_focus(AuxTab::from_sidebar(view)));
                }
            } else if matches!(focus, Focus::Outline | Focus::SearchDock | Focus::Terminal) {
                self.set_focus(Focus::Editor);
            }
        }
    }

    /// 把辅助标签 `tab` 移到右侧（`right` 为真）或左侧。
    pub(in crate::app) fn move_aux_tab(&mut self, tab: AuxTab, right: bool) {
        let target = if right {
            ViewPlacement::Right
        } else if tab == AuxTab::Outline {
            ViewPlacement::FilesBottom
        } else {
            ViewPlacement::Left
        };
        self.move_view(tab, target, None);
    }

    /// 视图离开了右侧：没有终端也没有别的视图时收起（右侧空白面板由顶栏按钮控制，不主动收起）。
    fn leave_dock(&mut self, dock: Dock) {
        if dock != self.right_dock()
            && !self.terminal.dock_has_tabs(dock)
            && !self.has_aux_tabs_in(dock)
        {
            self.set_dock_open(dock, false);
        }
    }

    /// 关闭 Git 历史模块时从窗口移除 Git 历史视图：所有停靠栏与左侧栏中的标签都去掉，
    /// 隐藏面板；焦点在里面时回到编辑区。
    pub(in crate::app) fn hide_git_history_view(&mut self) {
        let tab = AuxTab::GitHistory;
        self.git_hide_history_panel();
        self.panels.views.right.retain(|t| *t != tab);
        self.panels.views.bottom.retain(|t| *t != tab);
        self.panels
            .sidebar
            .views
            .retain(|view| *view != SidebarView::GitHistory);
        let (right_dock, bottom_dock) = (self.right_dock(), self.bottom_dock());
        let mut affected = Vec::new();
        if self.panels.views.active == Some(tab) {
            self.panels.views.active = None;
            affected.push(right_dock);
        }
        if self.panels.views.bottom_active == Some(tab) {
            self.panels.views.bottom_active = None;
            affected.push(bottom_dock);
        }
        if self.panels.sidebar.view == SidebarView::GitHistory
            && let Some(next) = self.left_views().last().copied()
        {
            self.panels.sidebar.view = next;
        }
        if matches!(
            self.focus,
            Focus::GitPanel | Focus::LogFilter | Focus::LogBranchSearch
        ) {
            self.set_focus(Focus::Editor);
        }
        for dock in affected {
            self.after_aux_tab_closed(dock);
        }
        self.relayout();
        self.request_redraw();
    }

    /// 关闭问题面板模块时从窗口移除问题视图：所有停靠栏中的标签都去掉，焦点在里面时
    /// 回到编辑区。
    pub(in crate::app) fn hide_problems_view(&mut self) {
        let tab = AuxTab::Problems;
        self.panels.views.right.retain(|t| *t != tab);
        self.panels.views.bottom.retain(|t| *t != tab);
        let (right_dock, bottom_dock) = (self.right_dock(), self.bottom_dock());
        let mut affected = Vec::new();
        if self.panels.views.active == Some(tab) {
            self.panels.views.active = None;
            affected.push(right_dock);
        }
        if self.panels.views.bottom_active == Some(tab) {
            self.panels.views.bottom_active = None;
            affected.push(bottom_dock);
        }
        if matches!(self.focus, Focus::Problems | Focus::ProblemsFilter) {
            self.set_focus(Focus::Editor);
        }
        for dock in affected {
            self.after_aux_tab_closed(dock);
        }
        self.relayout();
        self.request_redraw();
    }

    /// 停靠栏中的视图关闭或移走了：还有别的视图就显示最后一个，否则显示终端或空白。
    pub(in crate::app) fn after_aux_tab_closed(&mut self, dock: Dock) {
        if self.shown_aux_tab_in(dock).is_some() {
            return;
        }
        if let Some(&next) = self.aux_tabs_in(dock).last() {
            self.show_aux_tab(next);
            return;
        }
        // 焦点所在的视图已不再显示时交还编辑区。
        let left = match self.focus {
            Focus::Outline => self.outline_docked() && !self.outline_tab_shown(),
            Focus::Tree | Focus::GlobalQuery | Focus::GlobalReplace => false,
            Focus::GitPanel => self.shown_aux_tab_in(dock) != Some(AuxTab::GitHistory),
            _ => self.focus_in_docked_search() && !self.docked_search_shown(),
        };
        if left {
            self.set_focus(Focus::Editor);
        }
        self.leave_dock(dock);
        self.relayout();
        self.request_redraw();
    }

    /// 停靠栏 `dock` 的胶囊组里各个视图标签的位置，与绘制时使用同一份几何。
    pub(crate) fn dock_view_tabs(&self, dock: Dock) -> Vec<(Rect, AuxTab)> {
        let card = self.terminal_dock_card(dock);
        if card.w <= 0.0 || card.h <= 0.0 {
            return Vec::new();
        }
        let views = self.aux_tabs_in(dock);
        let y = card.y + (crate::app::terminal::header_height(card) - SEGMENT_H) / 2.0;
        let mut x = card.x + crate::app::terminal::tab_inset(card) + 2.0;
        if self.terminal_capsule_shown(dock) {
            // 第一个是「终端」胶囊。
            x += SEGMENT_W + SEGMENT_SPACING;
        }
        let mut out = Vec::with_capacity(views.len());
        for (i, view) in views.into_iter().enumerate() {
            if i > 0 {
                x += SEGMENT_SPACING;
            }
            out.push((Rect::new(x, y, SEGMENT_W, SEGMENT_H), view));
            x += SEGMENT_W;
        }
        out
    }

    /// 右侧视图标签的位置，与绘制时使用同一份几何。
    pub(crate) fn right_view_tabs(&self) -> Vec<(Rect, AuxTab)> {
        self.dock_view_tabs(self.right_dock())
    }

    /// 停靠栏 `dock` 的「终端」胶囊位置；没有停靠终端时为 `None`。
    pub(crate) fn dock_terminal_tab(&self, dock: Dock) -> Option<Rect> {
        if !self.terminal_capsule_shown(dock) {
            return None;
        }
        let card = self.terminal_dock_card(dock);
        if card.w <= 0.0 || card.h <= 0.0 {
            return None;
        }
        let y = card.y + (crate::app::terminal::header_height(card) - SEGMENT_H) / 2.0;
        let x = card.x + crate::app::terminal::tab_inset(card) + 2.0;
        Some(Rect::new(x, y, SEGMENT_W, SEGMENT_H))
    }

    /// 底部「终端」胶囊的位置。
    pub(crate) fn bottom_terminal_tab(&self) -> Option<Rect> {
        self.dock_terminal_tab(self.bottom_dock())
    }

    /// 正在拖动的视图 `tab` 在 (`x`, `y`) 松开时放到哪里，以及标出落点的区域。
    pub(crate) fn aux_drop_at(&self, tab: AuxTab, x: f32, y: f32) -> Option<(AuxDrop, Rect)> {
        let from = self.view_placement(tab);
        let right_dock = self.right_dock();
        let bottom_dock = self.bottom_dock();
        let card = self.terminal_dock_card(right_dock);
        let bottom_card = self.terminal_dock_card(bottom_dock);
        let editor = self.layout.editor;
        let sidebar = self.layout.sidebar;

        // 底部停靠栏或编辑区下边缘：移到下面视图区（收着时拖到底边打开）。
        let bottom_hit = (bottom_card.w > 0.0 && bottom_card.h > 0.0 && bottom_card.contains(x, y))
            .then_some(bottom_card)
            .or_else(|| {
                (editor.contains(x, y) && y > editor.bottom() - DROP_EDGE)
                    .then(|| Rect::new(editor.x, editor.bottom() - DROP_EDGE, editor.w, DROP_EDGE))
            });
        if let Some(area) = bottom_hit {
            if self.view_available(tab) || matches!(tab, AuxTab::Result(_)) {
                let tabs = self.dock_view_tabs(bottom_dock);
                let at = tabs.iter().filter(|(r, _)| r.x + r.w / 2.0 < x).count();
                return Some((AuxDrop::Place(ViewPlacement::Bottom, at), area));
            }
        }

        // 右侧停靠栏或编辑区右边缘：移到右侧视图区。
        let right_hit = (card.w > 0.0 && card.h > 0.0 && card.contains(x, y))
            .then_some(card)
            .or_else(|| {
                (editor.contains(x, y) && x > editor.right() - DROP_EDGE)
                    .then(|| Rect::new(editor.right() - DROP_EDGE, editor.y, DROP_EDGE, editor.h))
            });
        if let Some(area) = right_hit {
            if matches!(tab, AuxTab::Result(_)) || self.view_available(tab) {
                let tabs = self.right_view_tabs();
                let at = tabs.iter().filter(|(r, _)| r.x + r.w / 2.0 < x).count();
                return Some((AuxDrop::Place(ViewPlacement::Right, at), area));
            }
        }

        // 大纲标题行：拖回文件树下方。
        if tab == AuxTab::Outline && !self.outline_docked() {
            let outline = self.layout.outline;
            if outline.w > 0.0 && outline.contains(x, y) {
                return None;
            }
        }

        // 左侧栏：视图拖回左侧；大纲拖回左侧就是文件树下方。
        if sidebar.right() > 0.0 && sidebar.contains(x, y) {
            if tab == AuxTab::Outline {
                if matches!(from, ViewPlacement::Right | ViewPlacement::Bottom) {
                    return Some((AuxDrop::Place(ViewPlacement::FilesBottom, 0), sidebar));
                }
                return None;
            }
            if tab.sidebar_view().is_some() {
                let tabs = self.sidebar_tabs();
                let at = tabs.iter().filter(|(r, _)| r.x + r.w / 2.0 < x).count();
                if from == ViewPlacement::Left
                    || from == ViewPlacement::Right
                    || from == ViewPlacement::Bottom
                {
                    return Some((AuxDrop::Place(ViewPlacement::Left, at), sidebar));
                }
            }
        }
        None
    }

    /// 把拖动的视图 `tab` 放到 `drop`。
    pub(in crate::app) fn drop_aux_tab(&mut self, tab: AuxTab, drop: AuxDrop) {
        match drop {
            AuxDrop::Place(place, at) => self.move_view(tab, place, Some(at)),
        }
    }

    /// 正在拖出的视图：拖出了一段距离时返回它。
    pub(crate) fn dragged_aux_tab(&self) -> Option<AuxTab> {
        match self.pointer.drag {
            crate::app::Drag::AuxTab {
                tab, moving: true, ..
            } => Some(tab),
            _ => None,
        }
    }
    /// 停靠栏 `dock` 中当前显示的侧栏样式视图（文件、搜索、提交）。
    fn dock_sidebar_view(&self, dock: Dock) -> Option<AuxTab> {
        self.shown_aux_tab_in(dock)
            .filter(|tab| tab.sidebar_content_view().is_some())
    }

    /// 在终端面板排好之后，计算右侧停靠栏中侧栏视图（文件、搜索、提交）的区域。
    pub(in crate::app) fn place_right_sidebar(&mut self) {
        self.place_dock_sidebar(self.right_dock(), false);
    }

    /// 在终端面板排好之后，计算底部停靠栏中侧栏视图（文件、搜索、提交）的区域。
    pub(in crate::app) fn place_bottom_sidebar(&mut self) {
        self.place_dock_sidebar(self.bottom_dock(), true);
    }

    fn place_dock_sidebar(&mut self, dock: Dock, bottom: bool) {
        use crate::theme::{SIDEBAR_HEADER, TOP_BAR_END};
        if bottom {
            let l = &mut self.layout;
            l.bottom_sidebar = Rect::default();
            l.bottom_sidebar_header = Rect::default();
            l.bottom_tree = Rect::default();
            l.bottom_outline = Rect::default();
            l.bottom_tree_filter = Rect::default();
        } else {
            let l = &mut self.layout;
            l.right_sidebar = Rect::default();
            l.right_sidebar_header = Rect::default();
            l.right_tree = Rect::default();
            l.right_outline = Rect::default();
            l.right_tree_filter = Rect::default();
        }
        let Some(tab) = self.dock_sidebar_view(dock) else {
            return;
        };
        let card = self.terminal_dock_card(dock);
        if card.w <= 0.0 || card.h <= 0.0 {
            return;
        }
        let top = (card.y + crate::app::terminal::header_height(card)).max(TOP_BAR_END);
        let sidebar = Rect::new(card.x, card.y, card.w, (card.bottom() - card.y).max(0.0));
        let header = Rect::new(
            card.x,
            top,
            card.w,
            SIDEBAR_HEADER.min((card.bottom() - top).max(0.0)),
        );
        let mut tree = Rect::new(
            card.x,
            header.bottom(),
            card.w,
            (card.bottom() - header.bottom()).max(0.0),
        );
        let mut outline = Rect::default();
        let outline_in_same_dock = self.aux_tabs_in(dock).contains(&AuxTab::Outline);
        if tab == AuxTab::Files
            && self.config.outline != Some(false)
            && !outline_in_same_dock
            && tree.h > 0.0
        {
            let room =
                (tree.h - super::outline::OUTLINE_HEADER - super::outline::OUTLINE_MIN).max(0.0);
            let o = &self.panels.outline;
            let target = if o.open {
                o.height.clamp(super::outline::OUTLINE_MIN.min(room), room)
            } else {
                0.0
            };
            let body = o
                .motion
                .map_or(target, |(from, clock)| clock.between(from, target));
            let h = (super::outline::OUTLINE_HEADER + body.min(room)).min(tree.h);
            outline = Rect::new(tree.x, tree.bottom() - h, tree.w, h);
            tree.h -= h;
        }
        let l = &mut self.layout;
        if bottom {
            l.bottom_sidebar = sidebar;
            l.bottom_sidebar_header = header;
            l.bottom_tree = tree;
            l.bottom_outline = outline;
        } else {
            l.right_sidebar = sidebar;
            l.right_sidebar_header = header;
            l.right_tree = tree;
            l.right_outline = outline;
        }
    }

    /// 计算提交视图的规范几何，存进 `layout.commit_panel`。
    ///
    /// 左侧栏从顶栏下方开始；右侧或底部视图区从所在停靠栏的胶囊行下面开始。它不依赖绘制时
    /// 临时换入的 `layout.sidebar` 字段，所以绘制之外的命中、选择器定位和悬停提示都得到同一份
    /// 矩形，不会退回左侧栏几何。
    pub(in crate::app) fn place_commit_panel(&mut self) {
        let tab = AuxTab::Commit;
        let area = match self.view_placement(tab) {
            ViewPlacement::Left => {
                let sidebar = self.layout.sidebar;
                (self.left_active_view() == Some(SidebarView::Commit) && sidebar.right() > 0.0)
                    .then(|| {
                        let top = crate::theme::TOP_BAR_END.min(sidebar.bottom());
                        Rect::new(sidebar.x, top, sidebar.w, (sidebar.bottom() - top).max(0.0))
                    })
            }
            ViewPlacement::Right => {
                let dock = self.right_dock();
                let s = self.layout.right_sidebar;
                (self.shown_aux_tab_in(dock) == Some(tab) && s.w > 0.0 && s.h > 0.0).then(|| {
                    let top = self.layout.right_sidebar_header.y.max(s.y);
                    Rect::new(s.x, top, s.w, (s.bottom() - top).max(0.0))
                })
            }
            ViewPlacement::Bottom => {
                let dock = self.bottom_dock();
                let s = self.layout.bottom_sidebar;
                (self.shown_aux_tab_in(dock) == Some(tab) && s.w > 0.0 && s.h > 0.0).then(|| {
                    let top = self.layout.bottom_sidebar_header.y.max(s.y);
                    Rect::new(s.x, top, s.w, (s.bottom() - top).max(0.0))
                })
            }
            ViewPlacement::FilesBottom => None,
        };
        self.layout.commit_panel = area.unwrap_or_default();
    }

    /// 指针是否在某个停靠栏的侧栏视图（文件、搜索、提交）上。
    pub(crate) fn pointer_in_dock_sidebar(&self, x: f32, y: f32) -> Option<Dock> {
        if y < crate::theme::TOP_BAR_END {
            return None;
        }
        let right = self.right_dock();
        if self.dock_sidebar_view(right).is_some()
            && self.layout.right_sidebar.w > 0.0
            && self.layout.right_sidebar.contains(x, y)
        {
            return Some(right);
        }
        let bottom = self.bottom_dock();
        if self.dock_sidebar_view(bottom).is_some()
            && self.layout.bottom_sidebar.w > 0.0
            && self.layout.bottom_sidebar.contains(x, y)
        {
            return Some(bottom);
        }
        None
    }

    /// 指针是否在右侧视图区的侧栏视图（文件、搜索、提交）上。
    pub(crate) fn pointer_in_right_sidebar(&self, x: f32, y: f32) -> bool {
        self.pointer_in_dock_sidebar(x, y) == Some(self.right_dock())
    }

    /// 如果指针在某个停靠栏的侧栏视图上，临时把对应几何换进左侧栏字段执行 `f`。
    pub(in crate::app) fn with_pointer_sidebar_layout<R>(
        &mut self,
        x: f32,
        y: f32,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        match self.pointer_in_dock_sidebar(x, y) {
            Some(dock) => self.with_dock_sidebar_layout(dock, f),
            None => f(self),
        }
    }

    fn swap_dock_sidebar_fields(l: &mut crate::layout::Layout, dock: Dock, right_dock: Dock) {
        let bottom = dock != right_dock;
        l.sidebar_is_right = !bottom;
        l.sidebar_is_bottom = bottom;
        let (dock_sidebar, dock_header, dock_tree, dock_outline, dock_filter) = if bottom {
            (
                &mut l.bottom_sidebar,
                &mut l.bottom_sidebar_header,
                &mut l.bottom_tree,
                &mut l.bottom_outline,
                &mut l.bottom_tree_filter,
            )
        } else {
            (
                &mut l.right_sidebar,
                &mut l.right_sidebar_header,
                &mut l.right_tree,
                &mut l.right_outline,
                &mut l.right_tree_filter,
            )
        };
        std::mem::swap(&mut l.sidebar, dock_sidebar);
        std::mem::swap(&mut l.sidebar_header, dock_header);
        std::mem::swap(&mut l.tree, dock_tree);
        std::mem::swap(&mut l.outline, dock_outline);
        std::mem::swap(&mut l.tree_filter, dock_filter);
    }

    /// 临时换入停靠栏 `dock` 的侧栏几何执行 `f`，结束后恢复。
    pub(crate) fn with_dock_sidebar_layout<R>(
        &mut self,
        dock: Dock,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let right_dock = self.right_dock();
        let splitter = {
            let l = &mut self.layout;
            Self::swap_dock_sidebar_fields(l, dock, right_dock);
            std::mem::take(&mut l.splitter)
        };
        let result = f(self);
        {
            let l = &mut self.layout;
            Self::swap_dock_sidebar_fields(l, dock, right_dock);
            l.splitter = splitter;
            l.sidebar_is_right = false;
            l.sidebar_is_bottom = false;
        }
        result
    }

    /// 当前操作针对的侧栏是否为右侧（绘制或指针事件在右侧视图区时临时换入几何）。
    pub(crate) fn sidebar_hits_on_right(&self) -> bool {
        let (x, y) = self.pointer.mouse;
        self.layout.sidebar_is_right
            || self.pointer_in_dock_sidebar(x, y) == Some(self.right_dock())
    }

    /// 当前操作针对的侧栏是否为底部。
    pub(crate) fn sidebar_hits_on_bottom(&self) -> bool {
        let (x, y) = self.pointer.mouse;
        self.layout.sidebar_is_bottom
            || self.pointer_in_dock_sidebar(x, y) == Some(self.bottom_dock())
    }

    /// 当前侧栏标题行项目名的命中区域。
    pub(crate) fn project_hit(&self) -> Rect {
        if self.sidebar_hits_on_bottom() {
            self.hits.bottom_project
        } else if self.sidebar_hits_on_right() {
            self.hits.right_project
        } else {
            self.hits.project
        }
    }

    /// 当前侧栏标题行分支胶囊的命中区域。
    pub(crate) fn branch_hit(&self) -> Option<Rect> {
        if self.sidebar_hits_on_bottom() {
            self.hits.bottom_branch
        } else if self.sidebar_hits_on_right() {
            self.hits.right_branch
        } else {
            self.hits.branch
        }
    }

    /// 任一侧栏标题行分支胶囊的命中区域：当前侧没有时退回另一侧。
    pub(crate) fn any_branch_hit(&self) -> Option<Rect> {
        self.branch_hit()
            .or(self.hits.branch)
            .or(self.hits.right_branch)
            .or(self.hits.bottom_branch)
    }

    /// 用于绘制右侧侧栏视图：临时换入几何，执行 `f`。
    pub(crate) fn with_right_sidebar_layout<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        self.with_dock_sidebar_layout(self.right_dock(), f)
    }

    /// 用于绘制底部侧栏视图：临时换入几何，执行 `f`。
    pub(crate) fn with_bottom_sidebar_layout<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        self.with_dock_sidebar_layout(self.bottom_dock(), f)
    }
}
