<p align="center">
  <img src="./crates/ecode-app/assets/icon.svg" alt="ecode" width="128" />
</p>

<h1 align="center">Ecode</h1>

<p align="center">
  A lighter, faster, more comfortable desktop editor.
</p>

<p align="center">
  English | <a href="./README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://ecode.si"><img alt="Website" src="https://img.shields.io/badge/Website-ecode.si-black" /></a>
  <a href="https://discord.gg/6jd567tUkH"><img alt="Discord" src="https://img.shields.io/badge/Discord-Join-5865f2?logo=discord&logoColor=white" /></a>
  <a href="https://ecode.si/sponsor"><img alt="Sponsor" src="https://img.shields.io/badge/Sponsor-%E2%9D%A4-ea4aaa" /></a>
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/License-GPL--3.0--or--later-blue" /></a>
  <a href="https://github.com/DEEIX-AI/cpui"><img alt="Built with CPUI" src="https://img.shields.io/badge/Built%20with-CPUI-6e40c9" /></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-b7410e" />
  <img alt="Platforms" src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Linux%20%7C%20Windows-555" />
</p>

<p align="center">
  <a href="https://ecode.si/downloads"><img alt="Download Ecode" src="./.github/assets/download-en.svg" /></a>
</p>

## Overview

ecode is a desktop editor built with Rust and [CPUI](https://github.com/DEEIX-AI/cpui), our own UI toolkit. It starts in about a tenth of a second, stays light with large files open, and responds to every keystroke and scroll at once.

Ecode is pronounced /wɪŋk/, like *wink*. 

A blink takes 100–400 ms; Ecode goes from a cold start to its first frame in 95 ms, ready in the wink of an eye.

| Measure | Result |
| --- | --- |
| Cold start to first frame | 95 ms |
| Memory with a 100 MB file open | 35 MB |
| Opening a 3.9 GB file with 41 million lines | 154 ms |
| Keystroke to frame | 1.0 ms |
| Frame time while scrolling | 0.6 ms |

Measured on macOS; results vary with hardware and system load.

## Features

| Area | Capabilities |
| --- | --- |
| Editing | Multiple cursors, find and replace, split panes, native input methods, smooth scrolling in gigabyte-sized files, interactive color picker, and a Vim mode that also works in previews, the file tree, and Git logs |
| Syntax | Highlighting for common programming, markup, data, and configuration languages, with lightweight go-to-definition and find usages that need no language server |
| LSP | Language Server Protocol support with completions, hover, diagnostics, inlay hints, go-to-definition, find references, rename, and code actions, using built-in or project-selected servers |
| Formatting | Whole-file formatting through rustfmt, Prettier, Black, Ruff, gofmt, and other external tools |
| Preview | Live-editable Markdown with outline, math, and Mermaid diagrams, plus images, SVG, PDF and LaTeX (macOS and Windows, and PDF on Linux with poppler-utils), Word documents, and spreadsheets, with the source one click away |
| Git | Multi-repository support, worktrees, side-by-side diffs with word-level highlights, all uncommitted changes in one tab, staging area or checkbox commits, hunk staging, push, commit graph with branch tree and working-tree comparison, and blame |
| Project | A file tree, quick open, and project search that follows `.gitignore` and `files.exclude`, in the sidebar or a dialog, with results as a list or a tree |
| Terminal | An integrated terminal with split panes, tab groups, independent light/dark theme, and automatic project Python environments; save run configurations in `.ecode/run.json`, or run the current Python or shell script in the terminal |
| Remote | SSH remote: edit, search, format, use Git, and open terminals in folders on Linux, macOS and Windows hosts; on Windows, open folders in WSL distributions |
| Plugins | Extensible plugin system for custom commands, themes, languages, and language servers |
| Interface | Built-in light and dark themes, custom themes from JSON files, and a complete interface in English, Simplified Chinese, and Traditional Chinese |
| Modules | Git, the terminal, SSH remote, LSP, and plugins can each be turned off; the start page sets up appearance, theme, language, and modules on first launch |
| Updates | Signed in-app updates on all three platforms, with the release notes shown after each update |

On touchscreens, tap to press buttons and place the caret, double-tap to select a word, swipe to scroll, drag scrollbars and dividers, and hold for 500 ms to open the context menu. On Windows, the title bar and window edges also respond to touch, with the same snapping as the mouse.

Image, SVG, and PDF previews zoom with Ctrl (⌘ on macOS) and the wheel, a pinch, or Ctrl/⌘ with `+`, `-`, and `0`, keeping the point under the pointer in place. Scroll or drag to pan, and double-click to fit the window again.

To use Pyright for Python in one project, put `{"lsp":{"select":{"python":"pyright-langserver"}}}` in that folder’s `.ecode/config.json`. Choose a program name from the language’s configured commands, or from its built-in servers if no commands are configured. To use the server installed in the project’s own environment (`.venv`, `node_modules/.bin`, and similar), use `"environment"` as the value. Ecode asks for confirmation before starting the selected server. If the name isn’t recognised, Ecode falls back to the default server and shows a warning.

Open **Settings › Plugins › Browse** to get the official Ecode plugin list. Ecode downloads the listed commit from GitHub, verifies the selected plugin’s files, and installs only that plugin. Updates follow the versions in the list.

For manual installation, choose **Add Plugin** and select a Git URL, a folder or a ZIP archive. A repository keeps its plugins in `plugins/<directory>/plugin.json`. You can select the repository, its `plugins/` folder or an individual plugin folder. GitHub source ZIPs are also supported. When a source contains several plugins, choose which ones to install. Plugins installed from a Git URL check for updates on the repository’s default branch. Folder and ZIP installations are updated by installing a new copy.

## Platforms

| Platform | Requirements | Package |
| --- | --- | --- |
| macOS | macOS 11 or later, Apple silicon or Intel | Disk image, Homebrew |
| Linux | x86_64 or ARM64, glibc 2.28 or later, X11 or Wayland | AppImage, deb, rpm, Arch repository |
| Windows | Windows 10 1809 or later, x86_64 or ARM64 | NSIS, MSI, portable ZIP, winget, Scoop |

Download ecode from [ecode.si](https://ecode.si/downloads); every version is on [GitHub Releases](https://github.com/DEEIX-AI/Ecode/releases). ecode is developed and tested mainly on macOS.

On macOS, ecode is also available through Homebrew, and Homebrew installs update in the app.

```sh
brew install --cask ecode
```

On Windows, ecode is also available through winget and Scoop. winget installs update in the app; Scoop installs update with `scoop update ecode`.

```powershell
winget install DEEIX-AI.Ecode
scoop bucket add extras; scoop install extras/ecode
```

On Arch Linux and Arch-based distributions such as CachyOS and Omarchy (x86_64), install ecode from the official repository; it then updates with `sudo pacman -Syu`.

```bash
sudo pacman -S ecode
```

To use the signed ecode repository instead, which also serves Arch Linux ARM (aarch64), run this command. It adds the repository ahead of the others so that pacman installs and updates ecode from it; running it again reorders an earlier setup.

```bash
curl --proto '=https' --tlsv1.2 -fLO https://ecode.si/releases/arch/install-arch.sh && sudo bash install-arch.sh
```

The portable ZIP keeps settings and state in the `data` folder beside `ecode.exe`. Without that folder, they are kept in the user profile.

## Command Line

```bash
ecode .                  # open the current folder
ecode -a .               # add the current folder to the current window
ecode file.rs:12:5       # open a file at a line and column
ecode file.rs 12 5       # line and column as separate arguments (existing paths take priority)
ecode --wait file        # wait until the tab closes, for example as the Git editor
cargo build 2>&1 | ecode -   # read standard input
```

Homebrew, the Windows installers, winget, Scoop, and the deb, rpm, and Arch packages put `ecode` on `PATH`; the portable ZIP does not. On macOS, choose **Ecode → Install ecode Command…** in the menu bar or run **Shell Command: Install ecode Command** from the command palette; for the AppImage, use the command palette.

On macOS the app is launched by the system and does not inherit the environment of your shell. Run `ecode --new-instance` to keep it.

## Building from Source

ecode builds with Rust 1.99.1; `rust-toolchain.toml` selects the toolchain automatically.

```bash
cargo run --release                 # build and run
cargo run --release -- <path>       # open a file or folder
```

For versioning, signing configuration and release workflows, see [Releasing ecode](release/README.md).

## Development

```bash
cargo xtask test                    # test the crates changed since HEAD on macOS and Linux
cargo xtask test --all              # test the whole workspace on macOS and Linux
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo xtask bench                   # measure startup, memory, and scrolling against budgets
```

On Windows, use `cargo test --workspace --locked --no-fail-fast` to test the whole workspace.

The interface is written in Rust. Windows come from winit, and rendering is done on the CPU by [CPUI](https://github.com/DEEIX-AI/cpui)'s renderer, `cpui-render`. On macOS, frames are written directly to an IOSurface.

The workspace is split into crates by responsibility:

| Crate | Responsibility |
| --- | --- |
| `ecode-core` | Text, editing, undo, and diffing, independent of the interface |
| `ecode-syntax` | Syntax highlighting: built-in `limn` grammars and runtime hybrid-DFA language definitions |
| `ecode-search` | Project search, `.gitignore` and `files.exclude` filtering, and background search workers |
| `ecode-lsp` | Language Server Protocol client, server lifecycle, and protocol types |
| `ecode-editor` | Editor logic: documents, file tree, Git, and formatting |
| `ecode-emoji` | Emoji metadata and lookup tables |
| `ecode-vim` | Vim mode without the interface: key notation, the command table, parsing, and evaluation |
| `ecode-backend` | File system access for local paths and for paths on remote hosts |
| `ecode-server` | The server process that runs on a remote host and serves file operations over SSH |
| `ecode-watch` | Watches folders on the machine that holds them (WSL distributions, remote hosts) |
| `ecode-preview` | Previews for images, SVG, Markdown, PDF, Word documents, and spreadsheets |
| `ecode-typeset` | Layout for the Markdown preview |
| `ecode-pty` | Terminal emulation and the pseudo-terminal helper process |
| `ecode-config` | Configuration and state files |
| `ecode-i18n` | Interface strings (Fluent bundles) |
| `ecode-version` | The product version, read from the `VERSION` file |
| `ecode-app` | The application: windows, events, and views |
| `ecode` | The executable's entry point, which only calls into `ecode-app` |
| `xtask` | Development automation: tests, benchmarks, and packaging |

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](.github/CONTRIBUTING.md) before you open a pull request, and open it against the `dev` branch. All contributors sign the [Contributor License Agreement](.github/CLA.md) and follow the [Code of Conduct](.github/CODE_OF_CONDUCT.md). To report a vulnerability, see [SECURITY.md](.github/SECURITY.md).

## Sponsorship

Ecode is free and open source. Thank you to every sponsor: your support goes into developing and maintaining Ecode.

- **Individuals:** monthly on Afdian, or once with WeChat Pay
- **Companies:** open to sponsorship and partnerships; please say what you have in mind when you write
- **Infrastructure:** CI runners, servers and other resources

To sponsor as an individual, visit [ecode.si/sponsor](https://ecode.si/sponsor), or:

<details>
<summary>Afdian and WeChat Pay</summary>
<br>

Afdian: [afdian.com/a/chenyme](https://afdian.com/a/chenyme)

<img src="https://ecode.si/sponsor/wechat.jpg" alt="WeChat Pay QR code" width="220">

</details>

For company or infrastructure sponsorship, write to [support@deeix.com](mailto:support@deeix.com) or [chenyme03@gmail.com](mailto:chenyme03@gmail.com).

Windows code signing is provided by [SignPath.io](https://signpath.io), with a certificate by the [SignPath Foundation](https://signpath.org). See our [Code Signing Policy](.github/SECURITY.md#code-signing-policy).

Want to be listed as a sponsor? Email [support@deeix.com](mailto:support@deeix.com) your name, and a message if you like.

## Contact

- Website: [ecode.si](https://ecode.si)
- Email: [support@deeix.com](mailto:support@deeix.com)
- Telegram: [t.me/deeix_chat](https://t.me/deeix_chat)
- Discord: [discord.gg/6jd567tUkH](https://discord.gg/6jd567tUkH)
- QQ group: 260867503
- X: [@DEEIX_AI](https://x.com/DEEIX_AI)

<img src="./.github/assets/qq-group.jpg" alt="QR code for QQ group 260867503" width="200" />

## Links

- [CPUI](https://github.com/DEEIX-AI/cpui)
- [Rust](https://www.rust-lang.org)
- [DEEIX AI](https://deeix.com)
- [LINUX DO](https://linux.do)

## License

ecode is licensed under the [GNU General Public License, version 3](LICENSE) or (at your option) any later version. Versions before 0.2.0 were released under the Apache License, Version 2.0. See [NOTICE](NOTICE).
