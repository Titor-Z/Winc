---
version: alpha
name: Ecode Settings
description: "Ecode 桌面编辑器「设置」浮层（⌘,）的界面设计系统：双栏模态卡片、左侧分类栏、右侧分组设置行及全部控件。深色（Ecode 夜航）为默认 token，浅色（Ecode 晴昼）以 day-* 前缀成对给出。"
colors:
  # 深色：Ecode 夜航（默认主题）
  frame: "#15171C"
  surface: "#1B1E24"
  popup: "#23272E"
  group-bg: "#23262C"
  border: "#2B2E33"
  popup-border: "#FFFFFF17"
  hover: "#2E3137"
  selected: "#263857"
  selected-inactive: "#36393E"
  separator: "#303338"
  scrim-strong: "#00000080"
  shadow: "#00000080"
  text: "#D4D8DF"
  text-muted: "#959CA8"
  text-dim: "#656C78"
  accent: "#78AEF2"
  accent-fill: "#3D6FC4"
  accent-soft: "#78AEF224"
  accent-soft-hover: "#78AEF238"
  on-accent: "#FFFFFF"
  error: "#F07F7F"
  warning: "#E2BA6A"
  switch-off: "#46494D"
  switch-knob: "#FFFFFF"
  segment-raised: "#414349"
  segment-edge: "#4B4E53"
  scrollbar: "#FFFFFF29"
  scrollbar-active: "#FFFFFF52"
  # 浅色：Ecode 晴昼
  day-frame: "#E9EBEF"
  day-surface: "#FBFBFC"
  day-popup: "#FFFFFF"
  day-group-bg: "#F3F3F4"
  day-border: "#E4E4E5"
  day-popup-border: "#00000014"
  day-hover: "#E8E8E9"
  day-selected: "#DAE3F5"
  day-selected-inactive: "#E9E9EA"
  day-separator: "#E2E2E3"
  day-scrim-strong: "#0000004D"
  day-shadow: "#00000024"
  day-text: "#24272E"
  day-text-muted: "#5C6370"
  day-text-dim: "#9AA0AB"
  day-accent: "#2B66D2"
  day-accent-fill: "#2B66D2"
  day-accent-soft: "#2B66D224"
  day-accent-soft-hover: "#2B66D238"
  day-on-accent: "#FFFFFF"
  day-error: "#C2373A"
  day-warning: "#9A6200"
  day-switch-off: "#D1D1D2"
  day-switch-knob: "#FFFFFF"
  day-segment-raised: "#FEFEFE"
  day-segment-edge: "#D5D5D6"
  day-scrollbar: "#0000002E"
  day-scrollbar-active: "#0000005C"
typography:
  product-name:
    fontFamily: "system-ui, -apple-system, 'SF Pro Text', 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', sans-serif"
    fontSize: 20px
    fontWeight: 400
    lineHeight: 1.54
  body:
    fontFamily: "system-ui, -apple-system, 'SF Pro Text', 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', sans-serif"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 1.54
  caption:
    fontFamily: "system-ui, -apple-system, 'SF Pro Text', 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', sans-serif"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.5
  section-heading:
    fontFamily: "system-ui, -apple-system, 'SF Pro Text', 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', sans-serif"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.5
  keycap:
    fontFamily: "system-ui, -apple-system, 'SF Pro Text', 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', sans-serif"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.33
rounded:
  scrollbar: 2px
  check: 3px
  row: 6px
  tab: 8px
  popup: 8px
  card: 12px
  pill: 9999px
spacing:
  hairline: 1px
  segment-gap: 2px
  nav-gap: 3px
  xs: 4px
  sm: 6px
  md: 8px
  control-inset: 10px
  header-inset: 12px
  inset: 14px
  group-gap: 16px
  pad: 20px
  bottom: 24px
  row: 40px
  row-tall: 54px
  control: 28px
components:
  settings-scrim:
    backgroundColor: "{colors.scrim-strong}"
  settings-card:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.card}"
    width: 800px
    height: 560px
  settings-nav:
    backgroundColor: "{colors.group-bg}"
    rounded: "{rounded.card}"
    width: 200px
  settings-nav-search:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.text-muted}"
    typography: "{typography.caption}"
    rounded: "{rounded.row}"
    height: 28px
  settings-nav-search-focus:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    typography: "{typography.caption}"
    rounded: "{rounded.row}"
    height: 28px
  settings-nav-item:
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.tab}"
    height: 28px
  settings-nav-item-active:
    backgroundColor: "{colors.selected-inactive}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.tab}"
    height: 28px
  settings-nav-item-hover:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.tab}"
    height: 28px
  settings-breadcrumb:
    textColor: "{colors.text-muted}"
    typography: "{typography.body}"
  settings-page-title:
    textColor: "{colors.text}"
    typography: "{typography.body}"
  settings-close-button:
    textColor: "{colors.text-muted}"
    rounded: "{rounded.row}"
    size: 28px
  settings-close-button-hover:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.row}"
  settings-section-heading:
    textColor: "{colors.text-dim}"
    typography: "{typography.section-heading}"
  settings-group:
    backgroundColor: "{colors.group-bg}"
    rounded: "{rounded.card}"
  settings-row:
    height: 40px
  settings-row-tall:
    height: 54px
  settings-row-hover:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.row}"
  settings-row-selected:
    backgroundColor: "{colors.selected-inactive}"
    rounded: "{rounded.row}"
  settings-row-label:
    textColor: "{colors.text}"
    typography: "{typography.body}"
  settings-row-label-disabled:
    textColor: "{colors.text-dim}"
    typography: "{typography.body}"
  settings-row-description:
    textColor: "{colors.text-muted}"
    typography: "{typography.caption}"
  settings-row-error:
    textColor: "{colors.error}"
    typography: "{typography.caption}"
  settings-reset-link:
    textColor: "{colors.text-dim}"
    typography: "{typography.body}"
  settings-reset-link-hover:
    textColor: "{colors.accent}"
    typography: "{typography.body}"
  settings-switch-off:
    backgroundColor: "{colors.switch-off}"
    rounded: "{rounded.pill}"
    width: 32px
    height: 18px
  settings-switch-on:
    backgroundColor: "{colors.accent}"
    rounded: "{rounded.pill}"
    width: 32px
    height: 18px
  settings-switch-knob:
    backgroundColor: "{colors.switch-knob}"
    rounded: "{rounded.pill}"
    size: 14px
  settings-stepper-button:
    backgroundColor: "transparent"
    textColor: "{colors.text-muted}"
    rounded: "{rounded.row}"
    width: 28px
    height: 28px
  settings-stepper-button-hover:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.text-muted}"
    rounded: "{rounded.row}"
  settings-stepper-button-disabled:
    textColor: "{colors.text-dim}"
    rounded: "{rounded.row}"
  settings-stepper-value:
    textColor: "{colors.text}"
    typography: "{typography.body}"
    width: 36px
    height: 28px
  settings-segment-track:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.tab}"
    height: 28px
  settings-segment-edge:
    backgroundColor: "{colors.segment-edge}"
    rounded: "{rounded.row}"
    height: 24px
  settings-segment-raised:
    backgroundColor: "{colors.segment-raised}"
    rounded: "{rounded.row}"
    height: 24px
  settings-segment-option:
    textColor: "{colors.text-muted}"
    typography: "{typography.caption}"
  settings-segment-option-selected:
    textColor: "{colors.text}"
    typography: "{typography.caption}"
  settings-choice-value:
    textColor: "{colors.text-muted}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    width: 150px
    height: 28px
  settings-choice-value-hover:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.row}"
  settings-input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    height: 28px
  settings-input-hover:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.row}"
  settings-input-focus:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    height: 28px
  settings-button:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    width: 96px
    height: 28px
  settings-button-hover:
    backgroundColor: "{colors.selected-inactive}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
  settings-button-primary:
    backgroundColor: "{colors.accent-fill}"
    textColor: "{colors.on-accent}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    height: 28px
  settings-button-soft:
    backgroundColor: "{colors.accent-soft}"
    textColor: "{colors.accent}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    height: 28px
  settings-button-soft-hover:
    backgroundColor: "{colors.accent-soft-hover}"
    textColor: "{colors.accent}"
    rounded: "{rounded.row}"
  settings-button-disabled:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.text-dim}"
    rounded: "{rounded.row}"
  settings-action-link:
    textColor: "{colors.accent}"
    typography: "{typography.body}"
  settings-action-link-hover:
    backgroundColor: "{colors.hover}"
    textColor: "{colors.accent}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    height: 30px
  settings-link-value:
    textColor: "{colors.text-muted}"
    typography: "{typography.body}"
    rounded: "{rounded.row}"
    width: 150px
    height: 28px
  settings-link-value-hover:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.row}"
  settings-keycap:
    backgroundColor: "{colors.selected-inactive}"
    textColor: "{colors.text-muted}"
    typography: "{typography.keycap}"
    rounded: "{rounded.row}"
    height: 20px
  settings-checkbox-off:
    backgroundColor: "transparent"
    textColor: "{colors.text-dim}"
    rounded: "{rounded.check}"
    size: 12px
  settings-checkbox-on:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.check}"
    size: 12px
  settings-theme-tile:
    backgroundColor: "{colors.popup}"
    rounded: "{rounded.row}"
  settings-theme-tile-selected:
    textColor: "{colors.text}"
    typography: "{typography.caption}"
    rounded: "{rounded.row}"
  settings-scrollbar:
    backgroundColor: "{colors.scrollbar}"
    rounded: "{rounded.scrollbar}"
    width: 4px
  settings-scrollbar-active:
    backgroundColor: "{colors.scrollbar-active}"
    rounded: "{rounded.scrollbar}"
    width: 4px
  settings-product-name:
    textColor: "{colors.text}"
    typography: "{typography.product-name}"
  settings-product-version:
    textColor: "{colors.text-muted}"
    typography: "{typography.body}"
  settings-product-version-hover:
    backgroundColor: "{colors.hover}"
    rounded: "{rounded.row}"
  settings-footer:
    textColor: "{colors.text-dim}"
    typography: "{typography.caption}"
---

# Ecode Settings

## Overview

Ecode 的设置页面是一张浮在主窗口之上的**双栏模态卡片**（`⌘,`）：左侧是分类导航与搜索框，右侧是当前分类的设置分组。它不是网页式的表单，而是一套面向长时间使用的桌面工具界面：底色克制、层次靠明度而不是粗线、每个控件的可点击范围都由 28 逻辑像素的网格与 6/8/12 三级圆角统一起来。

设计语言可以概括为 **Quiet Utility**：安静、精确、可预期。

- **安静**：窗口底色与卡片底色接近，只靠 `colors.group-bg`、`colors.surface` 和 `colors.frame` 之间的 2%–4% 明度差区分层次；没有装饰性分割线、没有彩色大标题。
- **精确**：所有行高、控件高度、缩进都来自固定标尺（28 / 40 / 54 像素），界面文字只用 `13px` 与 `12px` 两级字号（「关于」页产品名 20px 是唯一例外）。
- **可预期**：强调色只出现在当前开关、选中缩略图、可操作链接和焦点环上；普通文字永远是 `text` 或 `text-muted`。

设置页随应用主题实时换色，而不是一套固定配色。`colors` 中的无前缀 token 是默认深色主题 **Ecode 夜航**的实测值；`day-*` token 是默认浅色主题 **Ecode 晴昼**的对应值，两套 token 的语义键一一对应，换主题时**整组切换**，不混用。暖色浅色主题 **Ecode 宣纸**与 `day-*` 遵循同一组对比度关系。

## Colors

设置页只使用一套低彩度蓝灰中性色，加上四种语义色（强调蓝、错误红、提醒金、开关白）。

### 深色主题 · Ecode 夜航

- **Frame（`{colors.frame}` `#15171C`）：** 窗口最底层背景，仅在模态卡片之外的遮罩下隐约可见。
- **Surface（`{colors.surface}` `#1B1E24`）：** 卡片与编辑区底色，设置卡片的右栏、聚焦后的输入框、键帽之外的容器都使用它。
- **Group Background（`{colors.group-bg}` `#23262C`）：** 左侧分类栏与右侧每个设置分组卡的底色，是叠在 `surface` 上的一层浅灰，用来表示「一组」而不是「一页」。
- **Text（`{colors.text}` `#D4D8DF`）：** 设置项名称、当前页标题、选中分段文字；对 `group-bg` 的对比度为 10.6:1，对 `surface` 为 11.7:1。
- **Text Muted（`{colors.text-muted}` `#959CA8`）：** 说明文字、设置项当前取值、面包屑「设置」、未选中分段文字；对 `group-bg` 为 5.5:1，对 `surface` 为 6.0:1。
- **Text Dim（`{colors.text-dim}` `#656C78`）：** 占位符、装饰图标、未启用的步进按钮、分组小标题与「恢复默认」链接。它对 `group-bg` 只有 2.9:1，**低于正文 AA 要求**，只用于次要且可省略的信息；新实现中分组小标题优先使用 `text-muted`。
- **Accent（`{colors.accent}` `#78AEF2`）：** 链接、开关开启态、焦点环、选中缩略图外圈、错误提示之外的强调文字。对 `group-bg` 为 6.6:1。
- **Accent Fill（`{colors.accent-fill}` `#3D6FC4`）：** 主按钮实底与当前标签的底色；上面的文字使用 `on-accent`（白色，4.9:1）。
- **Error（`{colors.error}` `#F07F7F`）：** 校验失败的文字、错误外环。
- **Warning（`{colors.warning}` `#E2BA6A`）：** 安装缺失、工具不可用等可继续操作的提醒。
- **Hover（`{colors.hover}` `#2E3137`）：** 悬停底色与分段控件底槽。它是半透明中性色叠在 `group-bg` 上的合成值。
- **Selected Inactive（`{colors.selected-inactive}` `#36393E`）：** 左侧分类当前项、键盘选中行、键帽底色、普通按钮按下态。
- **Selected（`{colors.selected}` `#263857`）：** 带强调色的选中底色，用于勾选框/开关之外的持久选中态；设置页中使用较少。
- **Separator / Border（`{colors.separator}` `#303338`、`{colors.border}` `#2B2E33`）：** 组内行间 1px 分隔线与无焦点搜索框描边。

### 浅色主题 · Ecode 晴昼

浅色主题不是简单反相：底色略带灰（不刺眼），分组卡比编辑区底**更深**一档，悬停与分隔线用很淡的黑色叠加。成对的 `day-*` token 如下：

- **Surface（`{colors.day-surface}` `#FBFBFC`）** 与 **Group Background（`{colors.day-group-bg}` `#F3F3F4`）**：右栏与分组卡的底色。
- **Text（`{colors.day-text}` `#24272E`）**：对 `day-group-bg` 为 13.5:1，对 `day-surface` 为 14.5:1。
- **Text Muted（`{colors.day-text-muted}` `#5C6370`）**：对 `day-group-bg` 为 5.5:1，对 `day-surface` 为 5.9:1。
- **Text Dim（`{colors.day-text-dim}` `#9AA0AB`）**：仅作占位符、装饰图标与禁用态，对 `day-group-bg` 为 2.4:1，**不可用于正文**。
- **Accent（`{colors.day-accent}` `#2B66D2`）**：对 `day-group-bg` 为 4.8:1，对 `day-surface` 为 5.3:1。
- **Accent Fill（`{colors.day-accent-fill}` `#2B66D2`）**：白色 `day-on-accent` 在其上为 5.3:1。
- **Error（`{colors.day-error}` `#C2373A`）**：4.9:1；**Warning（`{colors.day-warning}` `#9A6200`）**：4.6:1。
- 其余对应：`day-frame`、`day-popup`、`day-border`、`day-popup-border`、`day-hover`、`day-selected`、`day-selected-inactive`、`day-separator`、`day-scrim-strong`、`day-shadow`、`day-accent-soft`、`day-accent-soft-hover`、`day-switch-off`、`day-switch-knob`、`day-segment-raised`、`day-segment-edge`、`day-scrollbar`、`day-scrollbar-active`。

### 半透明 token 说明

`hover`、`separator`、`switch-off`、`scrollbar`、`popup-border`、`scrim-strong`、`shadow` 在源实现中是带 alpha 的中性色（深色用白、浅色用黑）。为了可直接使用，表中给出的是叠在常规底色上的**合成近似值**；需要叠在其它底色上时，请按「白/黑 + 对应不透明度」重新合成。`accent-soft` / `accent-soft-hover` 是 14% / 22% 的强调色底，只用于「更新」「一键更新」这类柔和按钮。

## Typography

界面字体是系统 UI 字体（macOS 的 SF Pro / PingFang SC，Windows 的 Segoe UI / 微软雅黑，Linux 的系统无衬线字体），并允许用户在设置中替换。设置页正文与控件只用两种字号、一个字重，靠颜色和位置建立层级，不靠粗体（唯一例外是产品名 20px）。

- **Product Name（`typography.product-name`，20px / 400 / 1.54）：** 仅用于「关于」页顶部的产品名 `Ecode`，比正文大 7 像素。设置页其余位置没有大标题。
- **Body（`typography.body`，13px / 400 / 1.54）：** 设置项名称、当前页标题、分段选项之外的按钮文字、输入值、菜单当前值、快捷键说明和链接。
- **Caption（`typography.caption`，12px / 400 / 1.5）：** 设置项说明、面包屑、未选中分段选项、缩略图名称、错误提示、版权声明。
- **Section Heading（`typography.section-heading`，12px / 400 / 1.5）：** 分组上方的小标题，字重与正文相同，只靠 `text-dim` 和上方 26px 的留白与组内容分开（对比度不足，见 Do's and Don'ts）。
- **Keycap（`typography.keycap`，12px / 400 / 1.33）：** 快捷键键帽内的文字。

文本截断规则：单行放不下时**末尾截断**加省略号（设置项名称、说明、按钮文字）；路径和文件名从中间截断以保留扩展名；下拉箭头、加号与闭合符号始终完整显示。说明文字最多折 3 行，多出的部分在最后一行末尾截断。

## Layout

设置卡片是一套**固定尺寸 + 内容滚动**的桌面布局，不是响应式栅格。默认卡片宽 `800px`、高 `560px`，与窗口四边至少保留 `32px` 边距；窗口更小时卡片等比缩小，内容在卡片内部滚动，分类栏与内容区各自独立滚动。卡片标题行可以拖动，卡片位置随之移动。

### 双栏结构

| 区域 | 尺寸 | 说明 |
| --- | --- | --- |
| 左侧分类栏 | 宽 `200px` | 底色 `group-bg` 与卡片左侧圆角贴合；顶部搜索框距卡片左边 `8px`（关闭按钮在左侧时让到其右），与右侧标题行垂直居中对齐 |
| 搜索框 | 高 `28px` | 固定在分类栏顶部；下方分类列表可滚动，列表左右缩进 `8px` |
| 分类项 | 高 `28px`，项间距 `3px` | 图标中心距行左 `16px`，文字从行左 `32px` 开始；圆角 `8px`（`rounded.tab`） |
| 右侧标题行 | 高 `52px` | 「设置 › 当前页」面包屑与右上角关闭按钮；左右内边距 `20px`，关闭按钮距卡片右 `12px`、尺寸 `28px` |
| 右侧正文 | 填满其余高度 | 左右内边距 `20px`，底部留白 `24px`；正文区在标题行下方被裁剪，滚动的内容不会压到标题上 |

独立设置窗口（平台以单独窗口打开设置时）没有遮罩和外投影，卡片铺满窗口；左侧栏与右侧之间多一条 1px 的 `separator` 竖线，正文分组最大宽度限制为 `680px` 并水平居中。

### 分组与行

- 每个分组是一张 `group-bg` 圆角卡（`rounded.card` = 12px），组与组之间间隔 `16px`。
- 带标题的分组：标题行高 `26px`，文字为 `section-heading`，与分组卡左缘对齐。
- 行高为 `40px`（单行）或 `54px`（名称下方有说明文字时）。名称与控件的左右内边距均为 `14px`（`spacing.inset`）。若整组每一项都有说明，则全组行高统一为 `54px`。
- 组内相邻两行之间有一条 1px 的 `separator` 细线，左右各缩进 `14px`，不与分组卡边缘相接。
- 行布局固定：**名称在左，控件靠右并垂直居中**。控件右缘与分组内分隔线右端对齐；文本/图标类控件的可交互底色向右多出 `8px`（`spacing.md`），使右缘视觉上仍然对齐。左侧名称区至少保留 `80px`，说明文字可用宽度为「控件左侧 − 行左侧 − 14px − 16px」。
- 两行高行的文字位置：名称在顶部 `5px` 起、高 `26px`；说明在名称下方（`top − 2px` 起），每行步进 `18px`。
- 行内数据说明（如「安装方法…」）与警告图标之间留 `10px`；组下方的文字按钮与分组卡之间留 `8px`，按钮高 `30px`、最小宽 `120px`，文字左缘相对组左缩进：有加号时为 `14 + 4.5 + 7.5 = 26px`，无加号时为 `14px`。

### 控件尺寸

| 控件 | 尺寸（逻辑像素） |
| --- | --- |
| 标准控件高 | `28px` |
| 开关 | `32 × 18px`，圆钮直径 `14px`，距边 `2px` |
| 步进器 | `−` 按钮 `28px` + 数值区 `36px` + `+` 按钮 `28px`，总宽 `92px`，高 `28px` |
| 分段控件（模式 / 语言 / 插件标签） | 轨道高 `28px`，内边距 `2px`，段间距 `2px`；「模式」三段宽分别为 `68 / 44 / 44px` |
| 下拉菜单当前值（Choice / Link） | `150 × 28px` |
| 字体或命令输入框（编辑态） | 高 `28px`；命令类输入框宽 `290px` |
| 普通按钮 / 检查更新按钮 | 宽 `96px`，高 `28px`；插件更新等短按钮按文字宽度加两侧 `12px` 内边距 |
| 数字加号 / 减号图标 | 边长 `8px`；文字按钮加号 `9px` |
| 快捷键键帽 | 高 `20px`，文字两侧各 `7px`；多键帽之间间隔 `6px` |
| 勾选框 | `12 × 12px`，圆角 `3px` |
| 滚动条滑块 | 宽 `4px`，圆角 `2px`，贴正文区右侧 |
| 主题缩略图 | 每排 4 张，间距横竖均 `14px`，宽高比 16:10；名称行高 `24px` |
| 应用图标缩略图 | 每排 4 个，图标 `60px`，名称行 `22px`，排间距 `8px` |
| 「关于」页产品信息 | 整行高 `164px`：图标距行顶 `20px`、边长 `64px`、下隔 `10px`、名称行 `28px`、再隔 `2px` 后版本号一行 `24px` |

## Elevation & Depth

设置浮层是 Ecode 中层级最高、面积最大的浮层，层次由**遮罩 + 阴影 + 细边**三者共同完成，不使用厚重的投影或毛玻璃。

- **遮罩（`colors.scrim-strong`）：** 铺满整个窗口，深色为 50% 黑、浅色为 30% 黑。它只用于压暗下层界面，让设置卡片浮起；卡片本身完全不透明。
- **卡片阴影（`colors.shadow`）：** 外投影模糊半径 `16px`、垂直偏移 `4px`，深色为 50% 黑、浅色为 14% 黑。阴影只画在卡片外侧，不进入卡片内部。
- **卡片细边（`colors.popup-border`）：** 外侧 1 像素的淡描边（深色 9% 白、浅色 8% 黑），先铺在卡片底色上再叠描边，保证深色卡片与深色窗口之间仍有清晰轮廓。
- **组内层次：** 分组卡不使用阴影，只靠 `group-bg` 与 `surface` 的一档明度差，以及行间 1px 的 `separator`。选中/悬停时在行内部铺一层圆角底色，不改变分组卡本身。
- **弹出菜单与提示框：** `rounded.popup`（8px）、`colors.popup` 底色（比 `surface` 亮一档），阴影略收：模糊 `12px`、垂直偏移 `4px`、颜色仍为 `colors.shadow`。

浅色主题里阴影几乎只是柔和的灰边；深色主题里阴影负责把卡片从被压暗的窗口里「托」起来。

## Shapes

圆角按层级分五档（`2 / 3 / 6 / 8 / 12px`）再加胶囊形，容器越大圆角越大：

- **`rounded.check`（3px）：** 12px 勾选框。
- **`rounded.row`（6px）：** 设置行悬停/选中底色、按钮、输入框、下拉值、键帽、分段控件的凸起段、主题缩略图。
- **`rounded.tab`（8px）：** 左侧分类项、分段控件底槽、插件标签底槽。
- **`rounded.popup`（8px）：** 浮动菜单与提示框。
- **`rounded.card`（12px）：** 设置卡片本身与每个设置分组卡。
- **`rounded.pill`（9999px）：** 开关轨道与圆钮。
- **`rounded.scrollbar`（2px）：** 4px 宽的滚动条滑块。

**形状规则：** 容器圆角永远大于其内部行/控件的圆角；分组卡是 12px，行内底色是 6px，键盘选中行内缩 `4px` 所以能在分组卡上露出清晰的圆角。不要出现直角矩形卡片或尖角按钮。

## Components

以下组件覆盖设置页的全部元素。**状态顺序**统一为：默认 → 悬停（`-hover`）→ 按下/选中（`-selected` 或 `-active`）→ 禁用（`-disabled`）。焦点（键盘导航）不单独换底色，而是在当前控件外画 `colors.accent` 外环（错误态用 `error`）：设置行输入框与键盘选中的链接为 1.5px 外扩，搜索框为 1 物理像素（随缩放对齐）。

### 卡片、遮罩与分类栏

- **Scrim（`settings-scrim`）：** 全窗口遮罩，`colors.scrim-strong`。
- **Settings Card（`settings-card`）：** `surface` 底、`rounded.card`、宽 800 高 560。左半为 `settings-nav`（`group-bg`、宽 200），右半为 `surface`；两栏之间不画分隔线，仅靠底色区分。
- **Category Search（`settings-nav-search` / `settings-nav-search-focus`）：** 高 28、圆角 6；未聚焦为 `hover` 合成底、放大镜图标 `text-dim`、占位符 `text-muted`；聚焦后底变 `surface` 并加 `accent` 外环，文字变 `text`。输入区从搜索框左缘 +26px 开始，右侧留 8px。
- **Nav Item（`settings-nav-item` / `-active` / `-hover`）：** 高 28、圆角 8；每项一个 16px 线性图标 + 文字；当前页铺 `selected-inactive`，悬停铺 `hover`，文字始终 `text`。模块关闭时该项高度按显示比例收缩至 0，文字仍垂直居中。
- **Breadcrumb / Page Title（`settings-breadcrumb`、`settings-page-title`）：** 标题行左侧写「设置」，`text-muted`；其后是 6.5px 的右向箭头（`text-dim`），再后是当前页名（`text`）。字号统一 `body`，不加粗。
- **Close Button（`settings-close-button` / `-hover`）：** 28×28、圆角 6、无底色，悬停铺 `hover`；图标为 7px 边长的 ×，颜色 `text-muted`。

### 分组与设置行

- **Section Group（`settings-group`）：** `group-bg`、圆角 12；下方可紧跟一个 `settings-action-link`（如「添加语言…」「安装方法…」）。
- **Setting Row（`settings-row` / `settings-row-tall`）：** 单行高 40、双行高 54；不可编辑的行整体以 `65%` 不透明度绘制。
- **Hover / Selected Row（`settings-row-hover` / `settings-row-selected`）：** 圆角 6 的行内底色。键盘选中铺 `selected-inactive`，在行内缩 4px 绘制，以便在分组卡上看出圆角；整行可点击的 Action 行则铺满整行。搜索命中的插件行与悬停的插件行铺 `hover`（同样内缩 4px）；普通设置行本身不铺悬停底色，只有右侧被指向的控件铺设各自的悬停态。
- **Row Label（`settings-row-label` / `settings-row-label-disabled`）：** `body`，颜色 `text`；禁用为 `text-dim`。放不下时末尾截断。
- **Row Description（`settings-row-description`）：** `caption`，`text-muted`，位于名称下方，最多 3 行，行距 18px。
- **Row Error（`settings-row-error`）：** `caption`，`error`。校验失败时也可替换输入框外环与下方说明。
- **Reset Link（`settings-reset-link` / `-hover`）：** 名称后跟 `10px` 再写「恢复默认」，平时 `text-dim`，悬停变 `accent`；点击热区比文字左右各宽 `4px`。

### 开关、步进器与分段控件

- **Switch（`settings-switch-off` / `-on` + `settings-switch-knob`）：** 32×18 胶囊轨道，关闭为 `switch-off`、圆钮在左；开启轨道为 `accent`、圆钮滑到右侧。圆钮 14px、白色、恒定；开关切换时圆钮用短促滑动过渡，开启色随之淡入。无文字标签，状态含义由行名称承担。
- **Stepper（`settings-stepper-button` / `-hover` / `-disabled` + `settings-stepper-value`）：** 「− 数值 ＋」三段，总高 28。两侧按钮平时透明、悬停铺 `hover`，图标颜色 `text-muted`；到达最小值时减号、最大值时加号变为 `text-dim` 的 50% 不透明度并禁用点击。中间数值区宽 36、文字垂直居中、颜色 `text`，使用界面正文字体。
- **Segmented Track / Thumb（`settings-segment-track`、`settings-segment-raised`、`settings-segment-edge`）：** 高 28 的 `hover` 底槽，圆角 8；选中段是内缩 2px 的凸起块，圆角 6，外沿先用 `segment-edge` 铺底，再内缩 0.5px 铺 `segment-raised`，形成一像素的浅浮雕边。段间距 2px。
- **Segment Option（`settings-segment-option` / `-selected`）：** `caption` 字；未选中 `text-muted`，选中或悬停变 `text`；悬停的未选中段额外铺 `hover` 圆角底。

### 取值、输入与按钮

- **Choice Value（`settings-choice-value` / `-hover`）：** 150×28 圆角 6 的无边框取值，右侧是 `text-dim` 的上下双箭头（表示可点击展开菜单），文字右对齐、通常为 `text-muted`；标为使用默认/内置项的取值（`dim`，如内置提交提示词）用 `text-dim`。悬停铺 `hover`。
- **Input / Focus（`settings-input` / `-hover` / `-focus`）：** 高 28、圆角 6。未编辑时与取值同样只显示文字，悬停铺 `hover`；进入编辑后底色变 `surface`（`editor_bg`），外沿先画 1.5px 的 `accent` 外环、再铺 `surface` 圆角底，文字 `text`。错误态外环改 `error`。输入框内左右各留 `10px`；字体选择框右端保留 26px 的下拉箭头区，悬停该区时铺 `hover` 圆角底。
- **Button（`settings-button` / `-hover`）：** `hover` 底、`text` 字、圆角 6、高 28、默认宽 96（按文字定宽时左右各留 12px）。悬停/按下改 `selected-inactive`，文字不变；禁用态见 `settings-button-disabled`（`hover` 底 + `text-dim`）。
- **Primary Button（`settings-button-primary`）：** 实心 `accent-fill`、文字 `on-accent`、圆角 6，用于对话框中唯一的主操作。悬停时整体不透明度收到 85%，不用更亮的蓝色。
- **Soft Action（`settings-button-soft` / `-hover`）：** `accent-soft` 底、`accent` 字、高 28、圆角 6，用于「更新」「更新全部」等柔和操作；悬停时底加深到 `accent-soft-hover`。插件更新提示的短按钮左右内边距为 12px。
- **Action Link（`settings-action-link` / `-hover`）：** 组下方的文字按钮：`accent` 字、`body`、高 30，文字前可带 9px 加号（加号中心在图标区中央）；悬停铺 `hover` 圆角底。危险或取消类（如取消主题替换）改用 `text-muted`，悬停变 `text`，不使用红色。
- **Link Value（`settings-link-value` / `-hover`）：** 与 Choice 同尺寸的右对齐链接，`text-muted` 字，后跟 9px 的外链箭头或右向箭头；悬停铺 `hover` 圆角底。
- **Checkbox（`settings-checkbox-off` / `-on`）：** 12×12、圆角 3；未选只有 `text-dim` 描边，选中铺 `accent` 并画白色勾，部分选中画白色横线。文字从方框左缘 +20px 开始。
- **Keycap（`settings-keycap`）：** 高 20、圆角 6、`selected-inactive` 底、`text-muted` 键名、文字两侧各 7px；多个键帽从右向左排列，间距 6px，悬停时键帽再叠一层 `hover`。

### 网格、滚动条与关于页

- **Theme Tile（`settings-theme-tile` / `settings-theme-tile-selected`）：** 每张缩略图是一幅该主题配色的小窗口示意，圆角 6，外沿始终有 1px 的 `popup-border` 细边；选中时在缩略图外包 2.5px 的 `accent` 外环，与缩略图之间隔 1px `group-bg`，悬停则为同样的外环换 `text-dim`；缩略图自身另有一圈 1px `popup-border` 细边。名称在缩略图下方 4px 居中，`caption`；选中 `text`，未选中 `text-muted`。应用图标网格复用同样的外环规则，外环宽度 3px、贴着图标可见底板的圆角。
- **Scrollbar（`settings-scrollbar` / `-active`）：** 4px 宽、圆角 2px 的细滑块，平时隐藏，滚动中或鼠标靠近正文右缘时淡入（`scrollbar`），悬停/拖动时加深为 `scrollbar-active`。滚动条轨道左缘位于正文右缘向左 `7px`（宽 4px），上下各留 `4px`。
- **Product Header（`settings-product-name`、`settings-product-version` / `-hover`）：** 「关于」页顶部的图标、产品名与版本号整体水平居中：64px 图标在上，`Ecode` 用 20px `product-name`，下一行是版本号（`body`、`text-muted`）。版本号是隐形复制按钮，悬停时只在其文字区域铺 `hover` 圆角底。图标出现时可分层渐显。
- **Footer Legal（`settings-footer` 视图）：** 「关于」页最后的版权与许可声明，`caption`、`text-dim`、水平居中，放不下时在末尾截断。

## Do's and Don'ts

- **Do** 所有颜色都从 `colors` token 取；换主题时整套切到 `day-*`（或其它主题对应的 token），不要在组件里硬编码十六进制值。
- **Do** 用 `group-bg` 表示「一组」，用 `hover` / `selected-inactive` 表示行级交互，用 `accent` 表示可操作与当前焦点。一个设置页里同时出现的强调色元素通常不超过 4 处。
- **Do** 保持「名称在左、控件靠右」的单行结构；需要补充说明时优先用双行行（54px），而不是把说明塞进名称或 tooltip。
- **Do** 控件统一高 28、圆角 6；分组卡统一圆角 12；每行左右内边距 14px，组内分隔线也从左右各缩进 14px。
- **Do** 用颜色之外的第二信号表达状态：选中缩略图同时有 2px 外环，开关同时有圆钮位置变化，步进器到边界时同时有禁用与变淡。
- **Do** 始终把 `text` / `text-muted` 与 `surface`、`group-bg` 搭配使用：`text` 对两种底色均 ≥ 10.6:1，`text-muted` 均 ≥ 5.5:1，满足 WCAG AA。
- **Do** 为键盘导航绘制 `accent` 外环（1–1.5px），不要只靠底色区分选中行。
- **Don't** 不要用 `text-dim` 承载必要信息：深色下它对 `group-bg` 为 2.9:1、浅色下为 2.4:1，均低于 4.5:1。它只用于占位符、装饰图标、禁用态和可选的「恢复默认」。源实现把分组小标题也画成 `text-dim`；新实现应改用 `text-muted`。
- **Don't** 不要在浅色主题下把 `accent` 文字放在 `hover`、`accent-soft` 或 `selected-inactive` 上：`day-accent` 在这些底色上为 4.0–4.4:1，略低于 AA；浅色主题的强调色文字优先放在 `day-surface` / `day-group-bg` 上。深色主题无此问题（≥ 5.0:1）。
- **Don't** 不要用纯黑或纯白做页面/卡片底色：深色用 `#1B1E24`–`#23262C` 的蓝灰层，浅色用 `#FBFBFC`–`#F3F3F4` 的灰白层，以降低长时间使用的眩光。
- **Don't** 不要混用圆角：分组卡 12px 内不要再放 12px 的卡片，行内控件最大 8px；不要在同一页混用直角与圆角控件。
- **Don't** 不要给设置行整行铺 `accent`，也不要用强调色实底做大面积背景；实心 `accent-fill` 只留给主按钮。
- **Don't** 不要新增超过两种的字号或使用粗体标题来制造层级；设置页的层级来自留白、`group-bg` 和文字明度。
- **Don't** 不要在深色主题下依赖白色圆钮与 `accent` 轨道之间的明度差（约 2.3:1）：开关状态必须同时靠圆钮左右位置和轨道颜色变化来识别。
