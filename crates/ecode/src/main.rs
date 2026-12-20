//! `ecode` 可执行文件的入口，程序的实现在 `ecode-app` 中。

// 不加时 Windows 每次启动 ecode 都会另开一个控制台窗口。
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    ecode_app::run();
}
