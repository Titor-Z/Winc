//! 全局问题列表：合并已打开文档、后台语言服务器缓存、插件与终端运行命令的全部诊断。
//!
//! 问题面板、文件树诊断摘要与状态栏问题计数共用同一份收集结果，按
//! `(Hub 诊断版本, 本窗口诊断版本, 打开文档签名)` 惰性缓存，诊断没有变化时不重新收集。
//! 收集顺序与旧的文件树汇总一致：已打开文档使用 `Document::diagnostics`（已合并该文档的
//! 服务器、插件与命令诊断），后台缓存只补充未打开的文件，插件与命令诊断只补充未打开的文件。

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::rc::Rc;

use ecode_lsp::{Position, PositionEncoding, Severity};

use crate::app::App;
use crate::app::lsp::LspSource;

/// 一条可展示、可跳转的问题。
#[derive(Debug, Clone)]
pub(crate) struct ProblemItem {
    /// 提供未打开文件诊断的服务器。
    pub(crate) source: Option<LspSource>,
    /// 文件路径。
    pub(crate) path: PathBuf,
    /// 协议位置。
    pub(crate) position: Position,
    /// 当前文档中的字符偏移；未打开文件时为 `None`。
    pub(crate) offset: Option<usize>,
    /// 字符偏移对应的文档版本。
    pub(crate) revision: Option<u64>,
    /// 换算位置所用的编码。
    pub(crate) encoding: PositionEncoding,
    /// 诊断说明。
    pub(crate) message: String,
    /// 诊断来源（如 `typescript`）。
    pub(crate) origin: Option<String>,
    /// 诊断编号。
    pub(crate) code: Option<String>,
    /// 诊断级别；服务器未标明时为 `None`，展示时按错误处理。
    pub(crate) severity: Option<Severity>,
}

impl ProblemItem {
    /// 展示和统计使用的严重级别：未标明时按错误处理。
    pub(crate) fn display_severity(&self) -> Severity {
        self.severity.unwrap_or(Severity::Error)
    }
}

/// 按文件分组的问题。
#[derive(Debug)]
pub(crate) struct ProblemGroup {
    /// 文件路径。
    pub(crate) path: PathBuf,
    /// 该文件的问题，按位置排序。
    pub(crate) items: Vec<ProblemItem>,
}

/// 一次收集的全局问题快照。
#[derive(Debug, Default)]
pub(crate) struct GlobalProblems {
    /// 按文件分组的问题。
    pub(crate) groups: Vec<ProblemGroup>,
    /// 错误总数。
    pub(crate) errors: usize,
    /// 警告总数。
    pub(crate) warnings: usize,
    /// 全部级别的问题总数。
    pub(crate) total: usize,
}

/// 问题的缓存键：Hub 与窗口的诊断版本以及打开文档签名。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProblemsKey {
    hub: u64,
    local: u64,
    open: u64,
}

/// 问题快照缓存。
#[derive(Default)]
pub(crate) struct ProblemsCache {
    key: Option<ProblemsKey>,
    snapshot: Option<Rc<GlobalProblems>>,
}

impl App {
    /// 打开文档的签名：文档编号、版本、路径与是否读完。打开、关闭、切换或编辑文档后变化。
    fn open_docs_signature(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.editor.documents.len().hash(&mut hasher);
        for doc in &self.editor.documents {
            doc.id.0.hash(&mut hasher);
            doc.revision.hash(&mut hasher);
            doc.is_pending().hash(&mut hasher);
            doc.path.hash(&mut hasher);
        }
        hasher.finish()
    }

    /// 当前窗口的全部问题快照；诊断变化时重新收集。
    pub(crate) fn problems_snapshot(&self) -> Rc<GlobalProblems> {
        let key = ProblemsKey {
            hub: self.lsp_hub().borrow().diagnostics_revision(),
            local: self.lsp.diagnostics_revision,
            open: self.open_docs_signature(),
        };
        {
            let cache = self.lsp.problems_cache.borrow();
            if cache.key == Some(key)
                && let Some(snapshot) = &cache.snapshot
            {
                return Rc::clone(snapshot);
            }
        }
        let snapshot = Rc::new(self.collect_problems());
        let mut cache = self.lsp.problems_cache.borrow_mut();
        cache.key = Some(key);
        cache.snapshot = Some(Rc::clone(&snapshot));
        snapshot
    }

    /// 返回全局问题的错误与警告总数。
    pub(crate) fn global_problem_counts(&self) -> (usize, usize) {
        let snapshot = self.problems_snapshot();
        (snapshot.errors, snapshot.warnings)
    }

    /// 返回全部问题的总数。
    pub(crate) fn global_problem_total(&self) -> usize {
        self.problems_snapshot().total
    }

    /// 重新收集全部来源的诊断并按文件分组。
    fn collect_problems(&self) -> GlobalProblems {
        let mut items: Vec<ProblemItem> = Vec::new();
        let mut open_paths: HashSet<PathBuf> = HashSet::new();
        let mut open_docs: HashSet<crate::app::DocumentId> = HashSet::new();

        // 1. 已打开文档：`doc.diagnostics(...)` 已合并该文档的全部 LSP、插件与命令诊断。
        for doc in self.editor.documents.iter().filter(|d| !d.is_pending()) {
            let Some(path) = &doc.path else { continue };
            open_paths.insert(path.clone());
            open_docs.insert(doc.id);
            let rope = doc.text().rope();
            let encoding = PositionEncoding::Utf32;
            for (range, item) in doc.diagnostics(0..usize::MAX) {
                let position = rope
                    .as_ref()
                    .and_then(|text| encoding.position(text, range.start))
                    .unwrap_or(item.range.start);
                items.push(ProblemItem {
                    source: None,
                    path: path.clone(),
                    position,
                    offset: Some(range.start),
                    revision: Some(doc.revision),
                    encoding,
                    message: item.message.clone(),
                    origin: item.source.clone(),
                    code: item.code.clone(),
                    severity: item.severity,
                });
            }
        }

        // 2. 后台 LSP 诊断（仅补充未打开文档，已打开文档已在步骤 1 收集）。
        {
            let hub = self.lsp_hub();
            let hub = hub.borrow();
            let owner = self.lsp_owner();
            for (key, server) in hub.servers() {
                let Some(caps) = &server.caps else { continue };
                if server.stopping || !hub.uses(key, owner) {
                    continue;
                }
                let documents = self.lsp.sessions.get(key).map(|s| &s.documents);
                let source = hub.running_key(key).map(LspSource);
                for diagnostics in server.diagnostics.values() {
                    if hub
                        .owner(key, &diagnostics.uri)
                        .is_some_and(|(o, _)| o != owner)
                    {
                        continue;
                    }
                    let is_open = (documents.into_iter().flatten())
                        .find(|(_, sent)| sent.uri == diagnostics.uri)
                        .is_some_and(|(&id, _)| open_docs.contains(&id));
                    if is_open {
                        continue;
                    }
                    let Some(path) = ecode_editor::shell::lsp_path(&key.root, &diagnostics.uri)
                    else {
                        continue;
                    };
                    if open_paths.contains(&path) {
                        continue;
                    }
                    for item in &diagnostics.items {
                        items.push(ProblemItem {
                            source: source.clone(),
                            path: path.clone(),
                            position: item.range.start,
                            offset: None,
                            revision: None,
                            encoding: caps.encoding,
                            message: item.message.clone(),
                            origin: item.source.clone(),
                            code: item.code.clone(),
                            severity: item.severity,
                        });
                    }
                }
            }
        }

        // 3. 未打开文件的插件与终端运行命令诊断。
        for (path, item) in self.plugin_problem_items().chain(self.run_problem_items()) {
            if open_paths.contains(path) {
                continue;
            }
            items.push(ProblemItem {
                source: None,
                path: path.to_path_buf(),
                position: item.range.start,
                offset: None,
                revision: None,
                encoding: PositionEncoding::Utf8,
                message: item.message.clone(),
                origin: item.source.clone(),
                code: item.code.clone(),
                severity: item.severity,
            });
        }

        build_snapshot(items)
    }
}

/// 把收集到的条目按文件分组、排序并统计各级数量。
fn build_snapshot(items: Vec<ProblemItem>) -> GlobalProblems {
    let mut by_path: HashMap<PathBuf, Vec<ProblemItem>> = HashMap::new();
    for item in items {
        by_path.entry(item.path.clone()).or_default().push(item);
    }
    let mut paths: Vec<PathBuf> = by_path.keys().cloned().collect();
    paths.sort();
    let mut snapshot = GlobalProblems::default();
    for path in paths {
        let mut items = by_path.remove(&path).unwrap_or_default();
        items.sort_by(|a, b| {
            (
                a.position.line,
                a.position.character,
                &a.message,
                &a.origin,
                &a.code,
            )
                .cmp(&(
                    b.position.line,
                    b.position.character,
                    &b.message,
                    &b.origin,
                    &b.code,
                ))
        });
        for item in &items {
            snapshot.total += 1;
            match item.display_severity() {
                Severity::Error => snapshot.errors += 1,
                Severity::Warning => snapshot.warnings += 1,
                Severity::Information | Severity::Hint => {}
            }
        }
        snapshot.groups.push(ProblemGroup { path, items });
    }
    snapshot
}

/// 诊断的来源与编号显示，如 `typescript(2322)`；都没有时为空。
pub(crate) fn problem_source_label(origin: Option<&str>, code: Option<&str>) -> String {
    match (
        origin.filter(|s| !s.is_empty()),
        code.filter(|s| !s.is_empty()),
    ) {
        (Some(origin), Some(code)) => format!("{origin}({code})"),
        (Some(origin), None) => origin.to_owned(),
        (None, Some(code)) => format!("({code})"),
        (None, None) => String::new(),
    }
}
