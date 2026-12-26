# IMS Games 桌面版

Windows x64 原生客户端，使用 Rust、[GPUI Liquid Glass](https://github.com/tylevnovik/gpui-liquid-glass) 和 Direct3D 11。读取 IMS Games 已发布的 JSON 快照。运行时无需 Python、Node、数据库、本地服务或浏览器内核。

![浅色主题中的发现页](docs/discover.png)

[评分与分布](docs/game.png)　·　[年度游戏](docs/awards.png)　·　[并排对比](docs/compare.png)　·　[窄窗口游戏库](docs/compact-robust.png)

## 开始使用

在 [桌面版 v0.1.0 发布页](https://github.com/tylevnovik/ims-games/releases/tag/desktop-v0.1.0) 下载 Windows x64 便携包。离线包包含 2026 年 6 月 11 日的数据，联网包按需读取网站。两个版本的程序相同，均无需安装。

1. 将 `IMS-Games-windows-x64.zip` 完整解压到任意目录，双击 `IMS-Games\ims-games.exe`。旁边的 `ims-data.zip` 请保持压缩状态。如果使用轻量联网包，首次打开时需要访问网站。
2. 按 `Ctrl + K` 搜索游戏。例如输入“黑神话悟空”即可找到 `Black Myth: Wukong`。按回车打开首条结果，也可以用上下键先选择一行。
3. 在详情中点击评分柱，直接阅读该分段的评论。展开评论可查看出处、评论人、权重及快照提供的摘要。通过媒体名称旁的“媒体档案”继续查看该媒体的历史表现。
4. 在游戏行点击书签收藏，点击双栏图标加入对比。按 `Ctrl + 7` 并排查看最多三款游戏。选满后需主动移除一款。
5. 在“说明与设置”中选择中文或英文、系统或指定明暗主题、玻璃或不透明导航、动效偏好和数据来源。窄窗口会自动折叠侧栏并保留当前排序用的分数列。

| 键盘操作 | 功能 |
| --- | --- |
| `Ctrl + 1` 至 `Ctrl + 8` | 按顺序打开发现、游戏库、历史榜单、年度游戏、评分媒体、我的收藏、游戏对比、说明与设置 |
| `Ctrl + K` / `Ctrl + F` | 搜索游戏 / 搜索当前列表、评论或试算媒体 |
| `↑`、`↓`、`Enter` | 在游戏库、媒体和收藏列表里选择、打开记录 |
| `Home`、`End`、`PgUp`、`PgDn` | 移动列表选择或滚动文档 |
| `Alt + ←` / `Alt + →` | 后退 / 前进，恢复筛选条件、页面与浏览位置 |
| `Ctrl + D` | 在游戏详情页切换收藏状态 |
| `Esc` | 清空搜索、关闭选择框或提示、收起评论，或退回上一页 |

语言、主题、材质、动效、侧栏偏好、收藏及对比项保存在 `%LOCALAPPDATA%\IMS Games\profile.json`。如读取失败，会保留原文件并提示本次修改仅在当前会话生效。游戏和媒体的外部原文链接会调用默认浏览器。

## 数据与评分

按以下顺序选择数据。显式指定的来源出错时会显示恢复入口，避免静默换用其他快照。

1. 命令行 `--data <目录或 ZIP>` 或 `--online`。
2. 环境变量 `IMS_DATA` 指向的目录或 ZIP。
3. 可执行文件同目录的 `ims-data.zip`，其次为同目录的 `data\meta.json` 所在目录。
4. 使用标准 Cargo 输出路径从源码启动时，尝试读取仓库中的 `site/public/data`。
5. [网站数据](https://tylevnovik.github.io/ims-games/data/meta.json)。只在首次载入时读取索引，游戏和媒体详情按需获取。在线模式使用 Windows TLS 和系统证书。

**切换与更新**　在设置中可打开其他 ZIP、导出目录或在线快照。切换仅对当前会话生效。切换成功会清空旧的浏览历史，保留按游戏 ID 保存的收藏和对比。切换失败会保留可用的数据。要长期更换离线包，退出后备份原包，将新包命名为 `ims-data.zip` 放在程序旁。只需解压外层发行包。

有效数据根目录包含 `meta.json`、`games.json`、`sources.json`、`games/<game_id>.json` 和 `sources/<source_id>.json`。每个 JSON 上限为 32 MiB。快照缺失的字段会留空或显示短横线。游戏库中的发行平台来自游戏索引，详情中的评论平台来自评论记录，两者可能不同。没有平台记录的评论可以在“未标注”中单独查看或试算。多平台评论会在各自的平台统计中出现，同一平台的重复标记只记一次。

- 游戏库沿用网站的评分排序规则，达到 75 条有效评分且有加权分的游戏优先。历史前 50 和 IMS 年度前十还要求发行年份明确，均在四舍五入前排序。
- 原始分、稳健分、校准分、加权分直接来自快照。外部基准单列展示。点击分布图按十分一档筛选，最后一档包含 100 分。
- 自定义评分是当前详情的本地试算，使用评论行提供的全局权重。可选语言、平台、媒体以及异常值过滤。至少 4 条有效评分时，过滤范围为 Q1 − 1.5 × IQR 到 Q3 + 1.5 × IQR。两个媒体权重开关按历史评分量分组，仅对至少 1,000 条的媒体乘 0.8，或对 1 至 99 条的媒体乘 1.1。未匹配媒体不加倍率。试算不改变正式分数、榜单和服务器数据。
- [中文检索词](assets/search-names.tsv) 为 246 款常用作品提供中文别名或简称，覆盖 2026 年 6 月 11 日快照中的历史评分前 100 和评论量前 100。未收录别名时请用原名，也可以搜索索引中提供的开发商或发行商。奖项名单在编译时读取 [网站的奖项数据](../site/src/lib/awards-data.ts)，按标题与年份匹配。未匹配时仍会显示获奖或提名信息，不跳转至同名续作。

## 从源码运行

在 Windows x64 上安装 Rustup、MSVC C++ 构建工具和带 `fxc.exe` 的 Windows SDK。项目的 [rust-toolchain.toml](rust-toolchain.toml) 选择 Rust 1.101.0。以下 PowerShell 命令均在仓库的 `desktop` 目录执行。首次构建需要访问 Cargo 和 GitHub。

```powershell
cargo run --locked --release
cargo run --locked --release -- --online
cargo run --locked --release -- --data ..\site\public\data
```

本地只有源码时可直接用网站模式。已有数据导出时可以只制作离线包，目标文件名必须是新的。以下命令会通过 Cargo 等待 Windows 图形程序退出并显示校验结果。

```powershell
cargo run --locked --release -- --data ..\site\public\data --pack ims-data.zip
cargo run --locked --release -- --data ims-data.zip --check
cargo run --locked --release -- --online --check
```

`--pack` 只写入索引及其引用的详情，先生成临时文件，校验通过后再发布为目标文件。离线 `--check` 逐条检查所有游戏和媒体的 ID、游戏有效评分数以及总评论数。在线检查只读取三个索引、一款游戏和一家媒体，避免遍历网站。

## 制作便携包

打包脚本需要 Python 3.11+ 标准库和 Rust 工具链的 `rust-docs` 组件，供收集第三方声明。打包会使用固定 UI 库版本附带的检查工具。命令会更新 `dist` 中同名发行 ZIP 及其 SHA-256 文件，已有的解压目录不变。

```powershell
rustup component add rust-docs
python package.py --data ..\site\public\data
python package.py --online-only
```

- `dist/IMS-Games-windows-x64.zip` 包含完整的离线快照，可选其他导出目录。
- `dist/IMS-Games-windows-x64-online.zip` 仅含程序、快速上手指南和依赖声明。打包时会做一次联网检查。
- 两类包均会验证 Windows x64 GUI 格式、玻璃渲染器、开发路径和 ZIP 完整性。构建缓存位于 `target/portable`。可通过 `--output <目录>` 改变发行目录。

## 开发与回归验证

[Cargo.toml](Cargo.toml) 同时固定 UI 库和它提供的 `gpui_renderer_d3d11`，升级时保持两个 `rev` 一致并更新 [Cargo.lock](Cargo.lock)。主程序不启用 UI 库默认特性，普通构建只选用 `serde`。构建脚本读取同仓库的奖项文件并编译应用图标和两幅 SVG 插画。发布后运行时无需这些源文件。

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
```

原生回放使用隐藏的 GPUI 窗口，按实际控件坐标点击、发送快捷键、输入检索词并核对状态。以下命令需要包含 Hades、Black Myth: Wukong、IGN、2024 年奖项等记录的完整快照，以及支持 Direct3D 11 的交互式 Windows 会话。选择新的截图目录，避免覆盖旧结果。测试不读取或覆盖用户配置。

```powershell
cargo run --locked --features capture -- --data ims-data.zip --verify snapshots/full
$env:IMS_SUITE = 'network'
try {
    cargo run --locked --features capture -- --data ims-data.zip --verify snapshots/network
} finally {
    Remove-Item Env:IMS_SUITE
}
```

不设置 `IMS_SUITE` 会执行离线回放的所有分组。也可指定 `home`、`game`、`sections`、`compare`、`filters` 或 `edge` 单独运行。`network` 单独检查从本地切到网站、打开详情并切回本地的过程。普通发行包没有回放入口。

评分分布直接使用为本项目开发的 [GPUI Liquid Glass 区间柱状图](contrib/README.md)。组件库提供渲染和键盘交互，客户端负责划分分数区间、统计评论和处理筛选。

代码按数据边界组织。`storage.rs` 处理加载、打包和校验，`catalog.rs` 管理索引、搜索和排序，`review.rs` 处理分布及试算，`profile.rs` 保存本地偏好。`ui/` 包含窗口、各页面、导航状态和回放。评分数据和评论内容的权利归原权利人所有。
