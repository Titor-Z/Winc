//! 工作区视图停靠在现场中的保存和恢复：右侧视图的顺序、正在显示的视图、左侧视图顺序，以及
//! 面板的展开、最大化和大小。结果标签的内容另见 `search_dialog::session`。

use winc_config::{AuxKind, AuxPanel, AuxSession};

use super::*;

/// 视图在现场中的名字。
fn view_key(tab: AuxTab) -> Option<&'static str> {
    match tab {
        AuxTab::Files => Some("files"),
        AuxTab::Search => Some("search"),
        AuxTab::Commit => Some("commit"),
        AuxTab::Outline => Some("outline"),
        AuxTab::Result(None) => Some("results"),
        AuxTab::Result(Some(crate::app::editor::definition::PlacesKind::Bookmarks)) => {
            Some("bookmarks")
        }
        AuxTab::Result(Some(_)) => None,
        AuxTab::GitHistory => Some("gitHistory"),
        AuxTab::Problems => Some("problems"),
    }
}

fn sidebar_view_key(view: SidebarView) -> &'static str {
    match view {
        SidebarView::Files => "files",
        SidebarView::Search => "search",
        SidebarView::Commit => "commit",
        SidebarView::GitHistory => "gitHistory",
    }
}

impl App {
    /// 右侧（`right` 为真）或下方的停靠面板。
    pub(crate) fn side_dock(&self, right: bool) -> Dock {
        if right {
            self.right_dock()
        } else {
            self.right_dock().opposite()
        }
    }

    /// 右侧视图区在现场中的记录；没有可记的视图且面板收着时为 `None`。
    pub(in crate::app) fn aux_session(&self) -> Option<AuxSession> {
        let tabs: Vec<(AuxKind, bool)> = (self.result_tabs().into_iter())
            .filter_map(|tab| Some((self.saved_result_kind(tab)?, true)))
            .collect();
        let right_views: Vec<String> = self
            .right_views()
            .into_iter()
            .filter_map(view_key)
            .map(str::to_owned)
            .collect();
        let bottom_views: Vec<String> = self
            .bottom_views()
            .into_iter()
            .filter_map(view_key)
            .map(str::to_owned)
            .collect();
        let left_views: Vec<String> = self
            .left_views()
            .into_iter()
            .map(|view| sidebar_view_key(view).to_owned())
            .collect();
        let dock = self.right_dock();
        let state = self.terminal.dock(dock);
        let bottom_dock = self.bottom_dock();
        let bottom_state = self.terminal.dock(bottom_dock);
        if tabs.is_empty()
            && right_views.is_empty()
            && bottom_views.is_empty()
            && !state.open
            && state.motion.is_none()
            && !bottom_state.open
            && bottom_state.motion.is_none()
        {
            return None;
        }
        let panel = AuxPanel {
            open: state.open,
            maximized: state.maximized,
            shown: self.active_right_view().and_then(|tab| match tab {
                AuxTab::Outline => Some(AuxKind::Outline),
                AuxTab::Result(tab) => self.saved_result_kind(tab),
                _ => None,
            }),
        };
        let bottom = AuxPanel {
            open: bottom_state.open,
            maximized: bottom_state.maximized,
            shown: self.active_bottom_view().and_then(|tab| match tab {
                AuxTab::Outline => Some(AuxKind::Outline),
                AuxTab::Result(tab) => self.saved_result_kind(tab),
                _ => None,
            }),
        };
        let bookmarks = tabs.iter().any(|(kind, _)| *kind == AuxKind::Bookmarks);
        Some(AuxSession {
            search: self.search_session(),
            bookmarks: bookmarks.then(|| self.pinned_bookmarks_file()).flatten(),
            bottom,
            right: panel,
            height: self.terminal.height,
            width: self.terminal.width,
            tabs,
            bottom_views,
            bottom_active: self
                .active_bottom_view()
                .and_then(view_key)
                .map(str::to_owned),
            right_views,
            left_views,
            right_active: self
                .active_right_view()
                .and_then(view_key)
                .map(str::to_owned),
        })
    }

    /// 窗口建好时按现场恢复右侧视图区，在恢复终端之后调用。
    pub(in crate::app) fn restore_aux_for_window(&mut self) {
        if self.frame.bench.silent() || self.restoring_tabs() {
            return;
        }
        match self.current_session().and_then(|s| s.aux.clone()) {
            Some(aux) => self.restore_aux_session(Some(&aux)),
            None => {
                self.collapse_empty_docks(false);
                self.relayout();
            }
        }
    }

    fn parse_sidebar_views(keys: &[String]) -> Option<Vec<SidebarView>> {
        let mut views = Vec::new();
        for key in keys {
            let view = match key.as_str() {
                "files" => SidebarView::Files,
                "search" => SidebarView::Search,
                "commit" => SidebarView::Commit,
                "gitHistory" => SidebarView::GitHistory,
                _ => continue,
            };
            if !views.contains(&view) {
                views.push(view);
            }
        }
        (!views.is_empty()).then_some(views)
    }

    fn parse_right_views(&self, keys: &[String]) -> Vec<AuxTab> {
        let mut views = Vec::new();
        for key in keys {
            let tab = match key.as_str() {
                "files" => AuxTab::Files,
                "search" => AuxTab::Search,
                "commit" => AuxTab::Commit,
                "outline" => AuxTab::Outline,
                "gitHistory" => AuxTab::GitHistory,
                "problems" => AuxTab::Problems,
                "results" if self.search_dialog.docked => AuxTab::Result(None),
                "bookmarks"
                    if self.search_dialog.pins.iter().any(|(kind, _)| {
                        *kind == crate::app::editor::definition::PlacesKind::Bookmarks
                    }) =>
                {
                    AuxTab::Result(Some(crate::app::editor::definition::PlacesKind::Bookmarks))
                }
                _ => continue,
            };
            if !views.contains(&tab) {
                views.push(tab);
            }
        }
        views
    }

    fn parse_right_active(&self, key: &str) -> Option<AuxTab> {
        match key {
            "files" => Some(AuxTab::Files),
            "search" => Some(AuxTab::Search),
            "commit" => Some(AuxTab::Commit),
            "outline" => Some(AuxTab::Outline),
            "gitHistory" => Some(AuxTab::GitHistory),
            "problems" => Some(AuxTab::Problems),
            "results" if self.search_dialog.docked => Some(AuxTab::Result(None)),
            "bookmarks"
                if self.search_dialog.pins.iter().any(|(kind, _)| {
                    *kind == crate::app::editor::definition::PlacesKind::Bookmarks
                }) =>
            {
                Some(AuxTab::Result(Some(
                    crate::app::editor::definition::PlacesKind::Bookmarks,
                )))
            }
            _ => None,
        }
    }

    /// 按现场 `session` 恢复视图区，在恢复终端之后调用；没有记录时关掉空面板并回到默认布局。
    pub(in crate::app) fn restore_aux_session(&mut self, session: Option<&AuxSession>) {
        self.restore_result_tabs(session);
        self.panels.views.right.clear();
        self.panels.views.active = None;
        self.panels.views.bottom.clear();
        self.panels.views.bottom_active = None;
        if session.is_none() {
            self.panels.sidebar.views = crate::layout::BASE_VIEWS.to_vec();
        }
        let Some(session) = session else {
            self.collapse_empty_docks(false);
            if self.focus_in_docked_search() && !self.docked_search_shown() {
                self.set_focus(Focus::Editor);
            }
            // 默认开启问题面板：打开着目录且没有旧现场时，把问题面板放在底部并展开。
            if self.editor.workspace.is_some() && self.problems_module_enabled() {
                let tab = AuxTab::Problems;
                if !self.panels.views.bottom.contains(&tab) {
                    self.panels.views.bottom.push(tab);
                }
                let dock = self.bottom_dock();
                self.set_dock_active(dock, Some(tab));
                self.reveal_aux_panel(dock);
                if !self.terminal.dock(dock).open {
                    self.set_dock_open(dock, true);
                }
                self.set_focus(Focus::Editor);
            }
            self.relayout();
            self.request_redraw();
            return;
        };
        if let Some(left) = Self::parse_sidebar_views(&session.left_views) {
            self.panels.sidebar.views = left;
        } else {
            // 旧现场没有记录左侧顺序：默认视图都在左侧。
            self.panels.sidebar.views = crate::layout::BASE_VIEWS.to_vec();
        }
        let mut right = self.parse_right_views(&session.right_views);
        // 兼容旧现场：结果标签记在右侧的，没有新顺序字段时补到右侧末尾。
        if session.right_views.is_empty() {
            for &(kind, is_right) in &session.tabs {
                if !is_right {
                    continue;
                }
                let tab = match kind {
                    AuxKind::Search if self.search_dialog.docked => AuxTab::Result(None),
                    AuxKind::Bookmarks
                        if self.search_dialog.pins.iter().any(|(k, _)| {
                            *k == crate::app::editor::definition::PlacesKind::Bookmarks
                        }) =>
                    {
                        AuxTab::Result(Some(crate::app::editor::definition::PlacesKind::Bookmarks))
                    }
                    _ => continue,
                };
                if !right.contains(&tab) {
                    right.push(tab);
                }
            }
        }
        for &(kind, is_right) in &session.tabs {
            if !is_right {
                continue;
            }
            let tab = match kind {
                AuxKind::Search if self.search_dialog.docked => AuxTab::Result(None),
                AuxKind::Bookmarks
                    if self.search_dialog.pins.iter().any(|(k, _)| {
                        *k == crate::app::editor::definition::PlacesKind::Bookmarks
                    }) =>
                {
                    AuxTab::Result(Some(crate::app::editor::definition::PlacesKind::Bookmarks))
                }
                _ => continue,
            };
            if !right.contains(&tab) {
                right.push(tab);
            }
        }
        self.panels.views.right = right;
        self.panels.views.bottom = self.parse_right_views(&session.bottom_views);

        // 右侧当前显示的视图：优先新的 right_active，其次旧记录的 shown。
        let active = session
            .right_active
            .as_deref()
            .and_then(|key| self.parse_right_active(key))
            .or_else(|| match session.right.shown {
                Some(AuxKind::Outline) => Some(AuxTab::Outline),
                Some(kind) => {
                    let result = match kind {
                        AuxKind::Search if self.search_dialog.docked => Some(None),
                        AuxKind::Bookmarks
                            if self.search_dialog.pins.iter().any(|(k, _)| {
                                *k == crate::app::editor::definition::PlacesKind::Bookmarks
                            }) =>
                        {
                            Some(Some(crate::app::editor::definition::PlacesKind::Bookmarks))
                        }
                        _ => None,
                    };
                    result.map(AuxTab::Result)
                }
                None => None,
            })
            .filter(|tab| self.panels.views.right.contains(tab));
        if let Some(AuxTab::Result(result)) = active {
            self.prepare_result_view(result);
        }
        self.panels.views.active = active;
        let bottom_active = session
            .bottom_active
            .as_deref()
            .and_then(|key| self.parse_right_active(key))
            .or_else(|| match session.bottom.shown {
                Some(AuxKind::Outline) => Some(AuxTab::Outline),
                Some(kind) => {
                    let result = match kind {
                        AuxKind::Search if self.search_dialog.docked => Some(None),
                        AuxKind::Bookmarks
                            if self.search_dialog.pins.iter().any(|(k, _)| {
                                *k == crate::app::editor::definition::PlacesKind::Bookmarks
                            }) =>
                        {
                            Some(Some(crate::app::editor::definition::PlacesKind::Bookmarks))
                        }
                        _ => None,
                    };
                    result.map(AuxTab::Result)
                }
                None => None,
            })
            .filter(|tab| self.panels.views.bottom.contains(tab));
        if let Some(AuxTab::Result(result)) = bottom_active {
            self.prepare_result_view(result);
        }
        self.panels.views.bottom_active = bottom_active;

        let dock = self.right_dock();
        if !self.panels.views.right.is_empty() || session.right.open {
            self.ensure_terminal_dock_group(dock);
        }
        self.terminal.dock_mut(dock).maximized = session.right.maximized;
        self.set_dock_open(dock, session.right.open);
        self.terminal.dock_mut(dock).motion = None;
        let bottom_dock = self.bottom_dock();
        if !self.panels.views.bottom.is_empty() || session.bottom.open {
            self.ensure_terminal_dock_group(bottom_dock);
        }
        self.terminal.dock_mut(bottom_dock).maximized = session.bottom.maximized;
        self.set_dock_open(bottom_dock, session.bottom.open);
        self.terminal.dock_mut(bottom_dock).motion = None;
        if session.height > 0.0 {
            self.terminal.height = session.height;
        }
        if session.width > 0.0 {
            self.terminal.width = session.width;
        }
        // 左侧当前视图不在左侧时换成剩下的最后一个。
        let left = self.left_views();
        if !left.contains(&self.panels.sidebar.view) {
            if let Some(&next) = left.last() {
                self.panels.sidebar.view = next;
            }
        }
        self.collapse_empty_docks(false);
        if self.focus_in_docked_search() && !self.docked_search_shown() {
            self.set_focus(Focus::Editor);
        }
        self.relayout();
        self.request_redraw();
    }
}
