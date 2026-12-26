# IMS Games

透明、可解释、可扩展的游戏评分聚合系统。

Transparent, explainable, and extensible game score aggregation system.

## 在线访问

**https://tylevnovik.github.io/ims-games/**

## Windows 原生客户端

[IMS Games 桌面版](desktop/README.md) 使用 Rust 和 [GPUI Liquid Glass](https://github.com/tylevnovik/gpui-liquid-glass)，可读取网站公开数据或本地离线包。支持中文别名搜索、评分试算、媒体档案、收藏与三款游戏并排对比。

[下载 Windows x64 离线包](https://github.com/tylevnovik/ims-games/releases/download/desktop-v0.1.0/IMS-Games-windows-x64.zip) · [轻量联网包](https://github.com/tylevnovik/ims-games/releases/download/desktop-v0.1.0/IMS-Games-windows-x64-online.zip) · [v0.1.0 发布说明与校验文件](https://github.com/tylevnovik/ims-games/releases/tag/desktop-v0.1.0)

解压外层 ZIP，双击 `IMS-Games\ims-games.exe`。离线包内的 `ims-data.zip` 请保持压缩状态。按 `Ctrl + K` 搜索游戏。

在装有 Rust MSVC 工具链和 Windows SDK 的电脑上运行以下命令即可启动。首次从源码运行时，如果没有本地快照，客户端会读取网站数据。

```powershell
Set-Location desktop
cargo run --locked --release
```

## 功能特性

### 游戏库（/games）
- 15,000+ 款游戏，支持搜索、年份/类型/平台筛选、多列排序
- 每款游戏展示 IMS 原始分、稳健分、校准分与加权分
- 开发者、发行商、类型、平台、简介等元数据（由 RAWG 数据集补全）

### 游戏详情页（/games/detail?id={id}）
- 分数分布柱状图（0-100 十档，显示均值与评论数）
- 评论表格：内联搜索、语言/平台筛选、点击列头排序
- 自定义评分权重面板：语言筛选、平台筛选、排除异常值、降低/提升媒体权重
- 外部基准分数对比（仅展示 OpenCritic 等非 Metacritic 基准）
- 语言分布与平台分布可视化

### GOAT — 史上最伟大游戏（/goat）
- 基于 IMS 加权分排名，仅纳入发行年份明确且至少 75 条评论的游戏
- #1 以金色奖杯卡片高亮展示
- Top 2-50 候选排行表格，可跳转游戏详情

### GOTY — 年度游戏（/goty）
- 覆盖 2014–2025 年，对比三大颁奖典礼年度游戏得主：
  - **The Game Awards (TGA)**：含提名列表
  - **BAFTA Games Awards**：含 Best Game 提名列表
  - **GDC Game Developers Choice Awards**：含 Game of the Year 提名列表
- 自动检测同年多奖"共识"游戏
- IMS 年度 Top 10 排名，获奖游戏行高亮标注
- 颁奖数据按官方归档页人工整理

### 其他页面
- **媒体源**（/sources）：800+ 家评论媒体及其历史表现指标
- **算法说明**（/methodology）：四种 IMS 分数类型的计算公式
- **数据来源**（/data-sources）：数据源、采集方式与版权说明

### 通用
- 中英双语（zh/en），语言切换持久化
- 移动端响应式设计（汉堡菜单、触摸优化、表格横向滚动）

## 技术栈

- **前端**：Astro 5 + React 19 + TypeScript + Tailwind CSS 3
- **前端运行时/包管理**：Bun 1.3.14
- **数据处理**：Python 3.11+、pandas、SQLite（通过 uv 管理）
- **部署**：GitHub Pages + GitHub Actions 自动化构建
- **数据库存储**：GitHub Release（SQLite 文件，CI 自动下载）

## 数据源

| 来源 | 内容 | 规模 |
|------|------|------|
| Metacritic Kaggle 数据集 | 评论分数、游戏标题 | 12,660 游戏 / 321,000 评论（当前本地快照 2024+ 覆盖很少） |
| OpenCritic 公开网页快照 | 游戏、媒体评分、评论链接 | 2024–2026 全量回填；1980–2023 可为尚无 OC 的游戏定向回填 |
| RAWG 数据集 | 开发者、发行商、类型、平台、简介、发行日期 | 889,000 游戏（匹配 11,997 款） |
| GOTY 颁奖数据 | TGA / BAFTA / GDC 年度最佳 | 2014–2025（官方归档人工整理） |

## 数据管线

```bash
# 1. 初始化数据库
uv run python scripts/init_db.py

# 2. 导入 Metacritic Kaggle 数据
uv run python scripts/import_metacritic_kaggle.py

# 3. 可选：导入 OpenCritic 官方 API / 清理旧 mock 数据
uv run python scripts/import_opencritic.py

# 4. 可选：回填 OpenCritic 公开网页快照（适合补 2024–2026）
uv run python scripts/import_opencritic_web.py --years 2024 2025 2026 --write --replace --workers 6 --sleep 0.05

# 5. 可选：为所有尚无 OpenCritic 评论的游戏回填 OC 数据并归并
uv run python scripts/import_opencritic_web.py --years 1980 1981 1982 1983 1984 1985 1986 1987 1988 1989 1990 1991 1992 1993 1994 1995 1996 1997 1998 1999 2000 2001 2002 2003 2004 2005 2006 2007 2008 2009 2010 2011 2012 2013 2014 2015 2016 2017 2018 2019 2020 2021 2022 2023 --write --only-existing-no-oc --min-opencritic-reviews 1 --workers 8 --sleep 0.02

# 或通过 build_all 一键执行（含后续归并重算）：
# uv run python scripts/build_all.py --include-opencritic-legacy

# 可选：用 Metacritic 产品页补全年份缺失的高分游戏元数据
uv run python scripts/import_metacritic_web.py --metadata-missing-years --write

# 6. 跨来源游戏匹配
uv run python scripts/match_games.py

# 7. 多源实体规范化：同一游戏/同一媒体多化一
uv run python scripts/canonicalize_entities.py

# 8. 归一化分数
uv run python scripts/normalize_scores.py

# 9. RAWG 数据补全（两轮匹配）
uv run python scripts/enrich_from_rawg.py
uv run python scripts/enrich_from_rawg_v2.py

# 10. 回填评论平台数据
uv run python scripts/backfill_review_platforms.py

# 11. 计算媒体指标
uv run python scripts/compute_source_metrics.py

# 12. 计算媒体权重
uv run python scripts/compute_weights.py

# 13. 计算游戏分数（IMS raw / robust / calibrated / weighted）
uv run python scripts/compute_game_scores.py

# 14. 导出静态 JSON
uv run python scripts/export_static_json.py

# 一键执行完整管线
uv run python scripts/build_all.py

# 一键执行，并补 OpenCritic 2024–2026 网页快照
uv run python scripts/build_all.py --include-opencritic-web

# 一键执行，并同时回填旧年份无 OpenCritic 的游戏
uv run python scripts/build_all.py --include-opencritic-web --include-opencritic-legacy

# 一键执行，并补 Metacritic 产品页中的缺失年份元数据
uv run python scripts/build_all.py --include-metacritic-metadata-repair

# 慢速/抽样调试：限制每年游戏数或调低并发
uv run python scripts/build_all.py --include-opencritic-web --opencritic-max-games 50 --opencritic-workers 2
```

## 本地开发

```bash
# 安装 Python 依赖
uv sync

# 运行数据管线（生成 public/data/*.json）
uv run python scripts/build_all.py

# 安装前端依赖
cd site && bun install

# 本地开发服务器
bun run dev

# 生产构建
bun run build
```

## 项目结构

```
├── scripts/                    # 数据处理管线
│   ├── config.py               # 配置（DB 路径、算法版本）
│   ├── init_db.py              # 初始化 SQLite 数据库
│   ├── import_metacritic_kaggle.py  # 导入 Kaggle 数据
│   ├── import_metacritic_web.py # Metacritic 网页评论/产品元数据修复
│   ├── import_opencritic_web.py # OpenCritic 公开网页快照回填
│   ├── canonicalize_entities.py # 多源游戏/媒体实体规范化
│   ├── normalize_scores.py     # 分数归一化
│   ├── compute_game_scores.py  # IMS 分数计算
│   ├── compute_source_metrics.py    # 媒体指标
│   ├── compute_weights.py      # 媒体权重
│   ├── enrich_from_rawg.py     # RAWG 匹配 v1
│   ├── enrich_from_rawg_v2.py  # RAWG 匹配 v2（模糊匹配）
│   ├── backfill_review_platforms.py # 评论平台回填
│   └── export_static_json.py   # 导出前端静态数据
├── site/                       # Astro 前端
│   ├── src/
│   │   ├── components/         # React 组件
│   │   │   ├── GameList.tsx         # 游戏列表（筛选/排序/分页）
│   │   │   ├── GameDetailClient.tsx  # 游戏详情（客户端渲染）
│   │   │   ├── ReviewTable.tsx       # 评论表格（搜索/筛选/排序）
│   │   │   ├── ScoreDistributionChart.tsx  # 分数分布图
│   │   │   ├── CustomWeightPanel.tsx       # 自定义权重面板
│   │   │   ├── GoatList.tsx          # GOAT 排行组件
│   │   │   └── GotyList.tsx          # GOTY 对比组件
│   │   ├── lib/
│   │   │   ├── types.ts             # TypeScript 类型定义
│   │   │   ├── i18n.ts             # 国际化翻译字典
│   │   │   ├── score.ts            # 分数计算逻辑（客户端）
│   │   │   ├── base.ts             # 基础路径工具
│   │   │   └── awards-data.ts      # GOTY 颁奖数据
│   │   ├── layouts/Layout.astro     # 全局布局（导航/页脚/语言切换）
│   │   └── pages/
│   │       ├── index.astro          # 首页
│   │       ├── games/index.astro    # 游戏库
│   │       ├── games/detail.astro    # 游戏详情（单路由，按需加载单个游戏 JSON）
│   │       ├── goat.astro           # GOAT 页面
│   │       ├── goty.astro           # GOTY 页面
│   │       ├── sources/index.astro  # 媒体源列表
│   │       ├── sources/detail.astro # 媒体详情（单路由，按需加载单个媒体 JSON）
│   │       ├── methodology.astro    # 算法说明
│   │       └── data-sources.astro   # 数据来源
│   └── public/data/            # 静态 JSON 数据（由管线生成）
├── desktop/                    # Windows 原生客户端与便携包构建工具
├── .github/workflows/          # GitHub Actions CI/CD
└── README.md
```

## IMS 评分算法

| 分数类型 | 计算方式 |
|---------|---------|
| **IMS Raw** | 所有归一化评论分数的简单均值 |
| **IMS Robust** | 截尾均值（去除最高/最低 5%），需 ≥20 条评论 |
| **IMS Calibrated** | z-score 校准，调整每个媒体的评分倾向 |
| **IMS Weighted** | 加权均值，权重基于样本量、区分度、类型/平台相关性 |

所有分数统一归一化至 0–100 量表。详细公式见 [/methodology](https://tylevnovik.github.io/ims-games/methodology/) 页面。

## License

本项目为研究与演示目的。游戏评分数据来自公开数据集，原始评分归属于相应媒体。
