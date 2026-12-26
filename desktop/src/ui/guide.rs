use super::*;
use gpui_liquid_glass::{Gauge, ProgressView, empty_state};

impl Client {
    pub(super) fn choose_data(&mut self, directory: bool, w: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let prompt = if directory {
            l.t("选择 JSON 数据目录", "Open JSON directory")
        } else {
            l.t("选择 IMS 数据包 (.zip)", "Open IMS data (.zip)")
        };
        let result = cx.prompt_for_paths(PathPromptOptions {
            files: !directory,
            directories: directory,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn_in(w, async move |view, cx| {
            let choice = result.await;
            let _ = view.update_in(cx, |this, w, cx| {
                w.focus(&this.focus, cx);
                match choice {
                    Ok(Ok(Some(paths))) if !paths.is_empty() => {
                        this.open(Location::Local(paths[0].clone()), cx)
                    }
                    Ok(Ok(_)) => (),
                    _ => {
                        this.notice
                            .error(l.t("无法打开选择窗口。", "Could not open the file picker."));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    fn appearance_panel(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let display = appearance::current(cx);
        let modes = [
            (l.t("跟随系统", "System"), Mode::System),
            (l.t("浅色", "Light"), Mode::Light),
            (l.t("深色", "Dark"), Mode::Dark),
        ];
        let materials = [
            (l.t("玻璃", "Glass"), Surface::Glass),
            (l.t("不透明", "Solid"), Surface::Solid),
        ];
        let motion = [
            (l.t("跟随系统", "System"), Motion::System),
            (l.t("减少动效", "Reduced"), Motion::Reduced),
            (l.t("完整动效", "Full"), Motion::Full),
        ];
        let settings = |label| {
            row()
                .gap(px(11.))
                .flex_shrink_0()
                .child(bold(label, 14., p.ink))
                .child(gap())
        };
        surface(p)
            .child(section(l.t("界面偏好", "Appearance"), p))
            .child(settings(l.t("语言", "Language")).child(Tabs::labels(
                "lang-switch",
                p,
                [
                    ("简体中文", l == Lang::Zh, Lang::Zh),
                    ("English", l == Lang::En, Lang::En),
                ],
                false,
                cx.listener(|this, v: &Lang, w, cx| {
                    this.prefs.lang = *v;
                    this.language(w, cx);
                    this.persist(cx);
                }),
            )))
            .child(settings(l.t("主题", "Theme")).child(Tabs::labels(
                "modes",
                p,
                modes.into_iter().map(|(n, v)| (n, v == display.mode, v)),
                false,
                cx.listener(|this, v: &Mode, w, cx| {
                    this.prefs.mode = *v;
                    appearance::set_mode(*v, w, cx);
                    this.persist(cx);
                }),
            )))
            .child(
                settings(l.t("导航材质", "Navigation surface")).child(Tabs::labels(
                    "materials",
                    p,
                    materials
                        .into_iter()
                        .map(|(n, v)| (n, v == display.surface, v)),
                    false,
                    cx.listener(|this, v: &Surface, w, cx| {
                        this.prefs.surface = *v;
                        appearance::set_material(*v, w, cx);
                        this.persist(cx);
                    }),
                )),
            )
            .when(
                !display.can_glass && display.surface == Surface::Glass,
                |d| {
                    d.child(paragraph(
                        l.t(
                            "当前系统环境不支持透明效果，已自动使用不透明界面。",
                            "Transparency is unavailable. Using solid controls.",
                        ),
                        p,
                    ))
                },
            )
            .child(settings(l.t("动效", "Motion")).child(Tabs::labels(
                "motion",
                p,
                motion.into_iter().map(|(n, v)| (n, v == display.motion, v)),
                false,
                cx.listener(|this, v: &Motion, w, cx| {
                    this.prefs.motion = *v;
                    appearance::set_motion(*v, w, cx);
                    this.persist(cx);
                }),
            )))
    }

    fn sources_panel(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let meta = &self.catalog.meta;
        let online = self.location == Location::Online;
        let status = if online {
            l.t("网站快照", "Website snapshot")
        } else {
            l.t("本地快照", "Local snapshot")
        };
        let label = match &self.location {
            Location::Local(path) => path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            Location::Online => WEBSITE.into(),
        };
        let hint = l.t(
            "切换快照后将返回首页并清空浏览历史，收藏与对比保留。网站模式按需联网获取详情。",
            "Switching snapshots returns home and clears navigation history. Saved games \
             and comparisons remain. Website mode loads details on demand.",
        );
        let web_label = if online {
            l.t("刷新网站数据", "Refresh site")
        } else {
            l.t("使用网站数据", "Use website")
        };
        let controls = row()
            .gap(px(9.))
            .flex_wrap()
            .child(probe(
                "pick-data",
                chip(
                    "zip",
                    Icon::FileArchive,
                    l.t("打开数据包", "Open ZIP"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, w, cx| this.choose_data(false, w, cx))),
            ))
            .child(
                chip("dir", Icon::Files, l.t("数据目录", "Folder"), false, p)
                    .on_click(cx.listener(|this, _, w, cx| this.choose_data(true, w, cx))),
            )
            .child(probe(
                "load-web",
                chip("online", Icon::Globe, web_label, false, p)
                    .on_click(cx.listener(|this, _, _, cx| this.open(Location::Online, cx))),
            ))
            .when(online && self.local.is_some(), |d| {
                d.child(probe(
                    "use-local",
                    chip(
                        "local",
                        Icon::HardDrive,
                        l.t("切回本地", "Use local data"),
                        false,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(origin) = this.local.clone() {
                            this.open(origin, cx);
                        }
                    })),
                ))
            });
        let feeds = meta.data_sources.iter().map(|s| {
            let name = match s.name.as_str() {
                "metacritic_kaggle" => "Metacritic · Kaggle",
                "metacritic_web" => "Metacritic",
                "opencritic_web" => "OpenCritic",
                other => other,
            };
            badge(name.to_owned(), p.muted)
        });
        surface(p)
            .child(
                row()
                    .gap(px(9.))
                    .child(section(l.t("数据来源", "Data sources"), p))
                    .child(gap())
                    .child(badge(status, p.blue)),
            )
            .child(bold(label, 14., p.ink).truncate())
            .child(
                text(
                    format!(
                        "{}   ·   IMS v{}   ·   {} {}",
                        date(Some(&meta.build_timestamp)),
                        meta.algorithm_version,
                        grouped(meta.total_reviews),
                        l.t("条评论", "reviews")
                    ),
                    13.,
                    p.muted,
                )
                .whitespace_normal(),
            )
            .child(controls)
            .child(paragraph(hint, p))
            .child(row().gap(px(6.)).flex_wrap().children(feeds))
    }

    fn rules(&self, p: Palette) -> Div {
        let l = self.lang();
        let methods = [
            (
                l.t("原始分", "Raw mean"),
                l.t(
                    "将每条可用评分换算为百分制，再求算术平均值。没有评分的记录不计入样本。",
                    "Take the arithmetic mean of all ratings normalized to 0–100. Reviews \
             without a score do not count.",
                ),
            ),
            (
                l.t("稳健分", "Trimmed mean"),
                l.t(
                    "样本达到 20 条后，分别去掉最高和最低的 5% 再求均值，条数向下取整。少于 20 \
             条沿用原始分。",
                    "For 20 or more ratings, drop the top and bottom 5% each, rounding the \
             number removed down. Otherwise use the raw score.",
                ),
            ),
            (
                l.t("校准分", "Calibrated mean"),
                l.t(
                    "媒体历史评分达到 10 条时，先用该媒体的均值和标准差算出 z 分数，\
             再换到全库均值和标准差。结果限制在 0–100 后求均值，样本不足的媒体保留原分。",
                    "For outlets with 10+ ratings, convert each score into an outlet z-score, \
             then project it onto the global mean and standard deviation. Clamp to \
             0–100 and average. Smaller outlets retain their original score.",
                ),
            ),
            (
                l.t("加权分", "Weighted mean"),
                l.t(
                    "将每条评分乘以媒体权重，求和后除以权重总和。权重考虑历史样本量、\
             区分度与覆盖面，依次尝试类型和平台的组合、类型、平台和全局权重，缺失时取 1。",
                    "Divide the sum of score × weight by the sum of weights. The model uses \
             sample size, discrimination and coverage. Look up genre plus platform, \
             genre, platform, global weight, then 1.",
                ),
            ),
            (
                l.t("试算与榜单", "Personal scores and charts"),
                l.t(
                    "评论行展示全局权重，媒体列表展示各场景的权重均值。\
             自定义评分使用全局权重与选中的评论，试算结果不会改变榜单。\
             历史榜和年度榜要求年份明确且至少有 75 条有效评分。",
                    "Review rows show global weights. The publications table averages weights \
             across contexts. Personal scores apply your filters to global weights and \
             never change rankings. Charts require a known year and at least 75 ratings.",
                ),
            ),
        ];
        surface(p)
            .child(section(l.t("IMS 如何计算评分", "How IMS works"), p))
            .children(methods.into_iter().enumerate().map(|(i, (name, detail))| {
                row()
                    .items_start()
                    .gap(px(14.))
                    .flex_shrink_0()
                    .child(number(format!("0{}", i + 1), 16., p.card[i % 4]).w(px(26.)))
                    .child(
                        col()
                            .flex_1()
                            .gap(px(4.))
                            .child(bold(name, 15., p.ink))
                            .child(paragraph(detail, p)),
                    )
            }))
    }

    pub(super) fn guide(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let panels = if self.area() >= 990. {
            row()
                .items_start()
                .child(self.appearance_panel(p, cx).flex_1())
                .child(self.sources_panel(p, cx).flex_1())
        } else {
            col()
                .child(self.appearance_panel(p, cx))
                .child(self.sources_panel(p, cx))
        };
        let about = surface(p)
            .child(section(l.t("关于数据", "About the data"), p))
            .child(paragraph(
                l.t(
                    "评论和评分来自 Metacritic 的 Kaggle 数据集、Metacritic 与 OpenCritic \
             公开网页快照。游戏元数据由 RAWG 补充，奖项来自项目整理的 TGA、BAFTA 和 GDC \
             名单。部分年份、平台、开发者和外部链接缺失，未收录的信息显示为空或短横线。",
                    "Ratings come from the Kaggle Metacritic dataset and Metacritic and \
             OpenCritic web snapshots. RAWG supplements metadata. The project maintains \
             the TGA, BAFTA and GDC lists. Missing fields are omitted or shown as a dash.",
                ),
                p,
            ))
            .child(paragraph(
                l.t(
                    "静态快照用于评分聚合研究与演示，评分、摘要和游戏元数据归原权利人所有。\
             点击原文链接会在默认浏览器中打开对应网站。",
                    "Snapshots are intended for research and demonstration. Scores, excerpts and \
             metadata belong to their respective owners. External links open in your \
             default browser.",
                ),
                p,
            ))
            .child(
                row()
                    .gap(px(14.))
                    .children(external(
                        "site-link",
                        l.t("项目网站", "Website"),
                        WEBSITE,
                        p,
                    ))
                    .children(external(
                        "project-link",
                        l.t("项目源码", "Source code"),
                        "https://github.com/tylevnovik/ims-games",
                        p,
                    ))
                    .children(external(
                        "glass-link",
                        "GPUI Liquid Glass",
                        "https://github.com/tylevnovik/gpui-liquid-glass",
                        p,
                    )),
            );
        let keys = surface(p)
            .child(section(l.t("键盘操作", "Keyboard shortcuts"), p))
            .children(
                [
                    ("Ctrl K", l.t("从任意页面搜索游戏", "Search all games")),
                    (
                        "Ctrl F",
                        l.t(
                            "搜索当前列表或游戏评论",
                            "Search this list or the game’s reviews",
                        ),
                    ),
                    (
                        "Ctrl 1 – 8",
                        l.t("按侧栏顺序切换页面", "Switch sections in navigation order"),
                    ),
                    (
                        "↑ ↓   /   Enter",
                        l.t("选择并打开当前记录", "Select and open an entry"),
                    ),
                    (
                        "Alt ←   /   Alt →",
                        l.t("后退或前进", "Navigate back or forward"),
                    ),
                    (
                        "Ctrl D",
                        l.t("在游戏详情页切换收藏", "Toggle bookmark on the game page"),
                    ),
                    (
                        "Esc",
                        l.t(
                            "清空搜索、收起详情或后退",
                            "Clear search, collapse a row or go back",
                        ),
                    ),
                ]
                .into_iter()
                .map(|(key, label)| {
                    row()
                        .gap(px(12.))
                        .child(text(key, 14., p.blue).w(px(155.)))
                        .child(text(label, 14., p.ink))
                }),
            );
        self.document(
            col()
                .gap(px(15.))
                .child(
                    row()
                        .gap(px(10.))
                        .child(big(Route::Guide.title(l), 26., p.ink))
                        .child(gap())
                        .child(text(
                            format!("IMS Games   {}", env!("CARGO_PKG_VERSION")),
                            13.,
                            p.muted,
                        )),
                )
                .child(panels.w_full().gap(px(15.)).flex_shrink_0())
                .child(self.rules(p))
                .child(about)
                .child(keys),
            cx,
        )
    }

    fn compare_card(&self, slot: usize, i: usize, p: Palette, cx: &Context<Self>) -> Div {
        let g = &self.catalog.games[i];
        let l = self.lang();
        let color = p.card[slot];
        let gauge_id = ["left-score", "middle-score", "right-score"][slot];
        let title = tap(("compare-title", i))
            .w_full()
            .h(px(62.))
            .justify_center()
            .aria_label(g.title.clone())
            .rounded(px(10.))
            .child(
                bold(
                    g.title.clone(),
                    if self.narrow() { 15. } else { 17. },
                    p.ink,
                )
                .text_center()
                .whitespace_normal()
                .line_clamp(2),
            )
            .on_click(cx.listener(move |this, _, w, cx| this.go(Route::Game(i), w, cx)));
        let gauge = if let Some(value) = g.ims_weighted {
            row().w_full().justify_center().child(
                Gauge::new(
                    gauge_id,
                    l.t("加权分", "Weighted"),
                    (value / 100.) as f32,
                    color,
                )
                .caption(score(Some(value)))
                .size(if self.narrow() { 104. } else { 128. }),
            )
        } else {
            row()
                .w_full()
                .h(px(if self.narrow() { 104. } else { 128. }))
                .justify_center()
                .child(text("—", 22., p.muted))
        };
        let labels = [
            l.t("加权分", "Weighted"),
            l.t("原始分", "Raw"),
            l.t("稳健分", "Robust"),
            l.t("校准分", "Calibrated"),
        ];
        surface(p)
            .flex_1()
            .p(px(if self.narrow() { 12. } else { 18. }))
            .gap(px(11.))
            .child(
                row()
                    .gap(px(9.))
                    .child(badge(year(g), color))
                    .child(gap())
                    .child(self.collection_button(i, false, true, p, cx))
                    .child(probe(
                        format!("remove/{slot}"),
                        glyph_btn(
                            ("remove", slot),
                            Icon::X,
                            l.t("移出对比", "Remove from comparison"),
                            false,
                            p,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.mark(i, true, cx))),
                    )),
            )
            .child(title)
            .child(gauge)
            .child(row().justify_center().child(text(
                format!("{} {}", grouped(g.review_count), l.t("条评分", "ratings")),
                13.,
                p.muted,
            )))
            .child(hairline(p))
            .children(g.scores().into_iter().enumerate().map(|(j, n)| {
                col()
                    .gap(px(5.))
                    .child(
                        row()
                            .child(text(labels[j], 13., p.muted))
                            .child(gap())
                            .child(number(score(n), 16., p.ink)),
                    )
                    .child(
                        ProgressView::meter((gauge_id, j), labels[j], n.map(|v| (v / 100.) as f32))
                            .height(5.)
                            .color(color),
                    )
            }))
            .child(hairline(p))
            .child(paragraph(
                if g.platforms.is_empty() {
                    l.t("发行平台未标注", "Release platforms not listed")
                        .to_owned()
                } else {
                    g.platforms.join(" · ")
                },
                p,
            ))
            .child(paragraph(
                g.genres
                    .iter()
                    .map(|v| l.genre(v))
                    .collect::<Vec<_>>()
                    .join(" · "),
                p,
            ))
            .child(gap())
            .child(
                row().justify_center().child(
                    link(("compare-more", i), l.t("游戏详情", "Game details"), p).on_click(
                        cx.listener(move |this, _, w, cx| this.go(Route::Game(i), w, cx)),
                    ),
                ),
            )
    }

    pub(super) fn compare(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let count = self.prefs.compare.len();
        let add = || {
            chip(
                "compare-library",
                Icon::CirclePlus,
                l.t("从游戏库添加", "Add from library"),
                true,
                p,
            )
            .on_click(cx.listener(|this, _, w, cx| this.go(Route::Library, w, cx)))
        };
        if count == 0 {
            return empty_state(
                Icon::Columns2,
                l.t("并排比较游戏", "Compare games side by side"),
                l.t(
                    "在游戏库中点击双栏图标，或在详情页点击「加入对比」。最多选择三款游戏。",
                    "Use the columns icon in the library or Compare on a game page. Choose up to \
             three games.",
                ),
                p,
            )
            .child(probe("add-first", add()));
        }
        let items = self.prefs.compare.iter().enumerate().map(|(slot, id)| {
            if let Some(&i) = self.catalog.by_id.get(id) {
                self.compare_card(slot, i, p, cx)
            } else {
                surface(p)
                    .flex_1()
                    .child(text(
                        l.t("此快照未包含该游戏", "Missing from this snapshot"),
                        14.,
                        p.ink,
                    ))
                    .child(
                        chip(("forget", slot), Icon::X, l.t("移除", "Remove"), false, p).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.prefs.compare.remove(slot);
                                this.persist(cx);
                            }),
                        ),
                    )
            }
        });
        let title = row()
            .gap(px(10.))
            .child(big(Route::Compare.title(l), 26., p.ink))
            .child(badge(format!("{count} / 3"), p.blue))
            .child(gap())
            .when(count < 3, |d| d.child(add()));
        let grid = row()
            .w_full()
            .items_stretch()
            .flex_shrink_0()
            .gap(px(if self.narrow() { 9. } else { 14. }))
            .children(items)
            .when(count == 1, |d| {
                d.child(
                    col()
                        .flex_1()
                        .justify_center()
                        .items_center()
                        .gap(px(12.))
                        .child(icon(Icon::Columns2, 34., p.muted))
                        .child(paragraph(
                            l.t(
                                "再添加一款，比较评分和样本量。",
                                "Add another game to compare ratings and sample sizes.",
                            ),
                            p,
                        )),
                )
            });
        self.document(col().gap(px(17.)).child(title).child(grid), cx)
    }
}
