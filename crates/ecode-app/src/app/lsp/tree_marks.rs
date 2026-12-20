//! 文件树与 Git 改动列表的诊断摘要：按文件汇总 Error / Warning 数量，并把最高严重级别向上冒泡
//! 到各级父目录。
//!
//! 诊断条目统一来自全局问题快照（[`App::problems_snapshot`]），本模块只把快照汇总为按路径的
//! 计数与目录级别，供绘制列表时逐行 O(1) 查询。

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use ecode_lsp::Severity;

use crate::app::App;
use crate::app::lsp::GlobalProblems;

/// 单个文件的诊断计数摘要（仅计 Error 与 Warning）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct DiagSummary {
    pub errors: usize,
    pub warnings: usize,
}

impl DiagSummary {
    /// 诊断总数（Error + Warning）。
    pub(crate) fn total(self) -> usize {
        self.errors + self.warnings
    }

    /// 是否没有任何 Error / Warning。
    pub(crate) fn is_empty(self) -> bool {
        self.errors == 0 && self.warnings == 0
    }

    /// 最高严重级别（Error 优先于 Warning）。
    pub(crate) fn severity(self) -> Option<Severity> {
        if self.errors > 0 {
            Some(Severity::Error)
        } else if self.warnings > 0 {
            Some(Severity::Warning)
        } else {
            None
        }
    }
}

/// 缓存的诊断摘要：各文件的精确计数，以及文件与父目录的最高严重级别。
#[derive(Default)]
pub(super) struct TreeMarks {
    /// 上次汇总所用的全局问题快照，用于判断是否需要重建。
    built_from: RefCell<Option<Rc<GlobalProblems>>>,
    files: RefCell<HashMap<PathBuf, DiagSummary>>,
    dirs: RefCell<HashMap<PathBuf, Severity>>,
}

impl App {
    /// 返回文件 `path` 当前的诊断摘要（合并 LSP、插件与命令诊断，按已打开文档去重）。
    pub(crate) fn file_diagnostics(&self, path: &Path) -> DiagSummary {
        self.ensure_tree_marks();
        self.lsp
            .tree_marks
            .files
            .borrow()
            .get(path)
            .copied()
            .unwrap_or_default()
    }

    /// 返回文件树中 `path`（文件或其后代目录）的最高诊断严重级别（Error 优先于 Warning）。
    pub(crate) fn tree_diagnostic_severity(&self, path: &Path) -> Option<Severity> {
        self.ensure_tree_marks();
        let cache = &self.lsp.tree_marks;
        cache
            .files
            .borrow()
            .get(path)
            .and_then(|s| s.severity())
            .or_else(|| cache.dirs.borrow().get(path).copied())
    }

    /// 确保 `tree_marks` 与当前全局问题快照同步。
    fn ensure_tree_marks(&self) {
        let snapshot = self.problems_snapshot();
        let cache = &self.lsp.tree_marks;
        let fresh = cache
            .built_from
            .borrow()
            .as_ref()
            .is_some_and(|last| Rc::ptr_eq(last, &snapshot));
        if fresh {
            return;
        }
        let (files, dirs) = self.build_tree_marks(&snapshot);
        *cache.files.borrow_mut() = files;
        *cache.dirs.borrow_mut() = dirs;
        *cache.built_from.borrow_mut() = Some(snapshot);
    }

    /// 把全局问题快照汇总为按文件的 Error / Warning 计数，并把最高严重级别冒泡到父目录。
    fn build_tree_marks(
        &self,
        snapshot: &GlobalProblems,
    ) -> (HashMap<PathBuf, DiagSummary>, HashMap<PathBuf, Severity>) {
        let mut files: HashMap<PathBuf, DiagSummary> = HashMap::new();
        for group in &snapshot.groups {
            let mut summary = DiagSummary::default();
            for item in &group.items {
                match item.severity {
                    Some(Severity::Error) => summary.errors += 1,
                    Some(Severity::Warning) => summary.warnings += 1,
                    _ => {}
                }
            }
            if !summary.is_empty() {
                files.insert(group.path.clone(), summary);
            }
        }
        let roots: Vec<&Path> = self
            .editor
            .workspace
            .as_ref()
            .map(|ws| ws.folders().collect())
            .unwrap_or_default();
        let dirs = bubble_severities(&files, &roots);
        (files, dirs)
    }
}

/// 将含诊断的文件最高严重级别向上冒泡到各级父目录，最多到对应的工作区根目录（含）。
fn bubble_severities(
    files: &HashMap<PathBuf, DiagSummary>,
    roots: &[&Path],
) -> HashMap<PathBuf, Severity> {
    let mut dirs: HashMap<PathBuf, Severity> = HashMap::with_capacity(files.len() * 2);
    for (path, summary) in files {
        let Some(severity) = summary.severity() else {
            continue;
        };
        let stop = roots.iter().copied().find(|root| path.starts_with(root));
        for ancestor in path.ancestors().skip(1) {
            if let Some(root) = stop
                && !ancestor.starts_with(root)
            {
                break;
            }
            dirs.entry(ancestor.to_path_buf())
                .and_modify(|cur| {
                    if severity == Severity::Error {
                        *cur = Severity::Error;
                    }
                })
                .or_insert(severity);
            if stop == Some(ancestor) {
                break;
            }
        }
    }
    dirs
}
