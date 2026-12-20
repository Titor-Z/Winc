//! 输出面板的数据模型与界面操作：按频道保存的只追加日志流，支持日志与纯文本两种格式。
//!
//! 日志格式的频道记录时间戳、级别与消息，绘制时拼成一行；纯文本频道原样保存来源写出的每一行。
//! 每个频道有行数上限，超出时丢弃最早的行。界面状态另记当前频道、滚动位置与是否跟随末尾。

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use winit::keyboard::{Key, NamedKey};

use crate::app::{App, Focus};

/// 输出面板每一行的高度（逻辑像素）。
pub(crate) const OUTPUT_ROW: f32 = 18.0;
/// 每个频道保留的最大行数。
pub(crate) const OUTPUT_MAX_LINES: usize = 5000;

/// 频道的输出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OutputFormat {
    /// 日志格式：每行记录时间戳、级别与消息，绘制时拼成前缀加消息。
    Log,
    /// 纯文本格式：来源写什么就显示什么。
    Plain,
}

/// 日志格式的级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OutputLevel {
    /// 普通信息。
    Info,
    /// 警告。
    Warn,
    /// 错误。
    Error,
}

impl OutputLevel {
    /// 级别在日志行里的文字。
    pub(crate) fn label(self) -> &'static str {
        match self {
            OutputLevel::Info => "info",
            OutputLevel::Warn => "warn",
            OutputLevel::Error => "error",
        }
    }
}

/// 输出面板中的一行。
pub(crate) enum OutputLine {
    /// 日志格式的一行。
    Log {
        /// 写入时刻的文字，如 `02:16:34.325`。
        time: String,
        /// 级别。
        level: OutputLevel,
        /// 消息正文。
        message: String,
    },
    /// 纯文本格式的一行。
    Plain(String),
}

impl OutputLine {
    /// 这一行绘制时显示的文字。
    pub(crate) fn text(&self) -> String {
        match self {
            OutputLine::Log {
                time,
                level,
                message,
            } => format!("{time} [{}] {message}", level.label()),
            OutputLine::Plain(text) => text.clone(),
        }
    }
}

/// 一个输出频道。
pub(crate) struct OutputChannel {
    /// 频道的稳定标识，用于写入时查找。
    pub(crate) id: &'static str,
    /// 输出格式。
    pub(crate) format: OutputFormat,
    /// 已保存的行，按写入先后排列。
    pub(crate) lines: VecDeque<OutputLine>,
}

impl OutputChannel {
    /// 频道在选择器上显示的名字。
    pub(crate) fn title(&self) -> &'static str {
        match self.id {
            "git" => ecode_i18n::t!("workspace-output-channel-git"),
            "plugin" => ecode_i18n::t!("workspace-output-channel-plugin"),
            "lsp-trace" => ecode_i18n::t!("workspace-output-channel-lsp-trace"),
            _ => self.id,
        }
    }
}

/// 输出面板的全部状态。
pub(crate) struct OutputLog {
    /// 全部频道，按选择器上的顺序排列。
    pub(crate) channels: Vec<OutputChannel>,
    /// 当前显示的频道下标。
    pub(crate) current: usize,
    /// 当前频道的竖直滚动位置（逻辑像素）。
    pub(crate) scroll: f32,
    /// 是否跟随末尾：有新行时滚到最底部。
    pub(crate) follow: bool,
}

impl Default for OutputLog {
    fn default() -> Self {
        Self {
            channels: vec![
                OutputChannel {
                    id: "git",
                    format: OutputFormat::Plain,
                    lines: VecDeque::new(),
                },
                OutputChannel {
                    id: "plugin",
                    format: OutputFormat::Plain,
                    lines: VecDeque::new(),
                },
                OutputChannel {
                    id: "lsp-trace",
                    format: OutputFormat::Log,
                    lines: VecDeque::new(),
                },
            ],
            current: 0,
            scroll: 0.0,
            follow: true,
        }
    }
}

impl OutputLog {
    /// 当前显示的频道。
    pub(crate) fn current_channel(&self) -> Option<&OutputChannel> {
        self.channels.get(self.current)
    }
}

/// 写入时刻的文字：UTC 时、分、秒与毫秒。
fn timestamp_text() -> String {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let total = duration.as_secs();
    let millis = duration.subsec_millis();
    let hours = (total / 3600) % 24;
    let minutes = (total / 60) % 60;
    let seconds = total % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}.{millis:03}")
}

impl App {
    /// 向频道 `id` 追加一行日志：按频道的格式（日志频道记录时间戳与级别，纯文本频道只记消息）。
    pub(crate) fn output_log(&mut self, id: &str, level: OutputLevel, message: impl Into<String>) {
        let Some(channel) = self.panels.output.channels.iter_mut().find(|c| c.id == id) else {
            return;
        };
        let line = match channel.format {
            OutputFormat::Log => OutputLine::Log {
                time: timestamp_text(),
                level,
                message: message.into(),
            },
            OutputFormat::Plain => OutputLine::Plain(message.into()),
        };
        channel.lines.push_back(line);
        while channel.lines.len() > OUTPUT_MAX_LINES {
            channel.lines.pop_front();
        }
        self.request_redraw();
    }

    /// 向纯文本频道 `id` 追加一行原文。
    pub(crate) fn output_plain(&mut self, id: &str, line: impl Into<String>) {
        let Some(channel) = self.panels.output.channels.iter_mut().find(|c| c.id == id) else {
            return;
        };
        channel.lines.push_back(OutputLine::Plain(line.into()));
        while channel.lines.len() > OUTPUT_MAX_LINES {
            channel.lines.pop_front();
        }
        self.request_redraw();
    }

    /// 用一段日志文本替换频道 `id` 的全部行：逐行按内容判断级别。
    pub(crate) fn output_log_text(&mut self, id: &str, text: &str) {
        if let Some(channel) = self.panels.output.channels.iter_mut().find(|c| c.id == id) {
            channel.lines.clear();
        }
        for line in text.lines() {
            let lower = line.to_ascii_lowercase();
            let level = if lower.contains("error") {
                OutputLevel::Error
            } else if lower.contains("warn") {
                OutputLevel::Warn
            } else {
                OutputLevel::Info
            };
            self.output_log(id, level, line);
        }
    }

    /// 打开顶栏频道选择器的菜单：在频道下拉下方弹出全部频道。
    pub(in crate::app) fn open_output_channel_menu(&mut self) {
        let Some(rect) = self
            .hits
            .panel_bar
            .iter()
            .flat_map(|list| list.iter())
            .find(|(_, hit)| *hit == crate::app::terminal::HeaderHit::OutputSelect)
            .map(|(rect, _)| *rect)
        else {
            return;
        };
        self.open_context_menu(
            crate::app::input::context_menu::MenuTarget::OutputChannel,
            crate::app::input::context_menu::menu_below(rect),
        );
    }

    /// 清空当前显示频道的全部行。
    pub(crate) fn clear_output_channel(&mut self) {
        if let Some(channel) = self
            .panels
            .output
            .channels
            .get_mut(self.panels.output.current)
        {
            channel.lines.clear();
        }
        self.panels.output.scroll = 0.0;
        self.panels.output.follow = true;
        self.request_redraw();
    }

    /// 切换输出面板显示的频道，回到开头并重新跟随末尾。
    pub(crate) fn select_output_channel(&mut self, index: usize) {
        if index >= self.panels.output.channels.len() {
            return;
        }
        self.panels.output.current = index;
        self.panels.output.scroll = 0.0;
        self.panels.output.follow = true;
        self.request_redraw();
    }

    /// 输出面板模块是否已开启，默认为是。
    pub(crate) fn output_module_enabled(&self) -> bool {
        self.config.output_enabled.unwrap_or(true)
    }

    /// 输出面板日志区域的位置：占满停靠视图的内容区。
    pub(crate) fn output_list_rect(&self) -> cpui_render::Rect {
        let dock = self.view_dock(crate::app::AuxTab::Output);
        self.dock_content_card(dock)
    }

    /// 输出面板当前频道的最大滚动位置（逻辑像素）。
    pub(crate) fn output_max_scroll(&self) -> f32 {
        let lines = self
            .panels
            .output
            .current_channel()
            .map_or(0, |channel| channel.lines.len()) as f32;
        let list = self.output_list_rect();
        (lines * OUTPUT_ROW - list.h).max(0.0)
    }

    /// 处理焦点在输出面板时的按键：方向键与翻页键滚动，`Home`/`End` 到首尾，`Esc` 回到编辑区。
    pub(crate) fn on_key_output(&mut self, key: &Key) {
        if matches!(key, Key::Named(NamedKey::Escape)) {
            self.set_focus(Focus::Editor);
            self.request_redraw();
            return;
        }
        let page = (self.output_list_rect().h / OUTPUT_ROW).floor().max(1.0) * OUTPUT_ROW;
        let max = self.output_max_scroll();
        let current = self.panels.output.scroll;
        let next = match key {
            Key::Named(NamedKey::ArrowDown) => (current + OUTPUT_ROW).min(max),
            Key::Named(NamedKey::ArrowUp) => (current - OUTPUT_ROW).max(0.0),
            Key::Named(NamedKey::PageDown) => (current + page).min(max),
            Key::Named(NamedKey::PageUp) => (current - page).max(0.0),
            Key::Named(NamedKey::Home) => 0.0,
            Key::Named(NamedKey::End) => max,
            _ => return,
        };
        self.panels.output.scroll = next;
        self.panels.output.follow = next >= max - 0.5;
        self.request_redraw();
    }
}
