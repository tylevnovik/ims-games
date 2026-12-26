use super::*;
use crate::review::{Estimate, bucket};
use gpui_liquid_glass::{HistogramBin, RankedItem, histogram, ranked_bars, surfaces::search_field};

impl Client {
    pub(super) fn game(&self, i: usize, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let g = &self.catalog.games[i];
        let Some((detail, counts)) = &self.current.game else {
            return div();
        };
        let tab = self.current.tab;
        let compact = self.narrow();
        let estimate = self.current.lens.estimate(&detail.reviews, &self.catalog);
        let actions = row()
            .gap(px(7.))
            .flex_shrink_0()
            .child(self.collection_button(i, false, compact, p, cx))
            .child(self.collection_button(i, true, compact, p, cx))
            .child(
                glyph_btn(
                    "copy-link",
                    Icon::Link,
                    l.t("复制网页版链接", "Copy web link"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let id = &this.catalog.games[i].game_id;
                    cx.write_to_clipboard(ClipboardItem::new_string(format!(
                        "{WEBSITE}/games/detail?id={id}"
                    )));
                    this.notice.done(l.t("已复制游戏链接", "Game link copied"));
                    cx.notify();
                })),
            );
        let title = g.title.clone();
        let header = row()
            .flex_shrink_0()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .id("game-title")
                    .flex_1()
                    .min_w_0()
                    .child(big(g.title.clone(), if compact { 23. } else { 28. }, p.ink).truncate())
                    .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx)),
            )
            .child(actions);
        let items = [
            (l.t("评分概览", "Overview"), Tab::Overview),
            (l.t("媒体评论", "Reviews"), Tab::Reviews),
            (l.t("自定义评分", "My score"), Tab::Personal),
        ];
        let tabs = Tabs::labels(
            "game-tabs",
            p,
            items.into_iter().map(|(label, t)| (label, tab == t, t)),
            false,
            cx.listener(|this, t: &Tab, w, cx| this.tab(*t, w, cx)),
        );
        let mut context = vec![];
        if l == Lang::Zh
            && !compact
            && let Some(label) = self.catalog.chinese_names[i]
        {
            context.push(label.to_string());
        }
        if g.release_year.is_some() {
            context.push(year(g));
        }
        context.push(format!(
            "{} {}",
            grouped(g.review_count),
            l.t("条评分", "ratings")
        ));
        if g.eligible() && g.release_year.is_some() {
            context.push(l.t("符合上榜条件", "Rank eligible").into());
        }
        let nav = row()
            .gap(px(10.))
            .flex_shrink_0()
            .child(tabs)
            .child(gap())
            .when_else(
                tab == Tab::Personal,
                |d| d.child(div().w(px(224.)).child(search_field(p, &self.query))),
                |d| d.child(text(context.join("   ·   "), 13., p.muted).truncate()),
            );
        let body = match tab {
            Tab::Overview => self.overview(g, detail, counts, estimate, p, cx),
            Tab::Reviews => self.review_table(detail, counts, p, cx),
            Tab::Personal => self.personal(g, counts, estimate, p, cx),
        };
        col()
            .flex_1()
            .pt(px(4.))
            .gap(px(14.))
            .child(header)
            .child(nav)
            .child(body)
    }

    fn score_strip(&self, g: &Game, estimate: Estimate, p: Palette) -> Div {
        let l = self.lang();
        row()
            .gap(px(if self.narrow() { 7. } else { 11. }))
            .w_full()
            .flex_shrink_0()
            .children(
                [
                    (l.t("IMS 加权分", "Weighted"), g.ims_weighted),
                    (l.t("原始分", "Raw"), g.ims_raw),
                    (l.t("稳健分", "Robust"), g.ims_robust),
                    (l.t("校准分", "Calibrated"), g.ims_calibrated),
                    (l.t("自定义评分", "My score"), estimate.score),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (label, value))| {
                    let color = match i {
                        0 => p.blue,
                        4 => p.card[1],
                        _ => p.ink,
                    };
                    col()
                        .flex_1()
                        .px(px(if self.narrow() { 12. } else { 17. }))
                        .py(px(14.))
                        .gap(px(5.))
                        .rounded(px(15.))
                        .border_1()
                        .border_color(if i == 0 {
                            tint(p.blue, 70)
                        } else {
                            rgb(p.divider)
                        })
                        .bg(if i == 0 {
                            rgb(p.selected)
                        } else {
                            rgb(p.sheet)
                        })
                        .child(bold(label, 13., if i == 0 { color } else { p.muted }).truncate())
                        .child(number(
                            score(value),
                            if self.narrow() { 27. } else { 32. },
                            color,
                        ))
                }),
            )
    }

    fn drill(&mut self, filter: ReviewFilter, w: &mut Window, cx: &mut Context<Self>) {
        self.current.reviews = filter;
        self.tab(Tab::Reviews, w, cx);
        self.refresh(cx);
    }

    fn histogram(&self, counts: &Counts, g: &Game, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let bins = counts.bins.iter().enumerate().map(|(index, &n)| {
            let color = match index {
                8.. => p.plus,
                6.. => p.card[1],
                4.. => p.amber,
                _ => p.minus,
            };
            let caption = if index == 9 {
                "[90,100]".to_owned()
            } else {
                format!("[{},{})", index * 10, index * 10 + 10)
            };
            HistogramBin::new(index.to_string(), caption, Some(n as u64), color, index)
                .description(format!(
                    "{}  ·  {n} {}",
                    bucket(index),
                    l.t("条评分", "ratings")
                ))
                .selected(self.current.reviews.bin == Some(index))
        });
        let bars = histogram(
            "distribution",
            p,
            bins,
            cx.listener(|this, &index: &usize, w, cx| {
                this.drill(
                    ReviewFilter {
                        bin: Some(index),
                        ..Default::default()
                    },
                    w,
                    cx,
                );
            }),
        );
        let hint = l.t(
            "每档 10 分，最后一档含 100 分。点击柱子查看对应评论。",
            "10-point intervals, including 100 in the last. Select a bar to read reviews.",
        );
        surface(p)
            .child(
                row()
                    .gap(px(10.))
                    .child(section(l.t("评分分布", "Score distribution"), p))
                    .child(gap())
                    .child(text(
                        format!("{}  {}", l.t("均值", "Mean"), score(g.ims_raw)),
                        13.,
                        p.muted,
                    )),
            )
            .child(bars)
            .child(text(hint, 12.5, p.muted).whitespace_normal())
    }

    fn coverage(&self, counts: &Counts, language: bool, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let (title, list, id, fg) = if language {
            (
                l.t("评论语言", "Review languages"),
                &counts.languages,
                "languages",
                p.card[1],
            )
        } else {
            (
                l.t("评论平台", "Review platforms"),
                &counts.platforms,
                "platforms",
                p.blue,
            )
        };
        let column = usize::from(language);
        let expanded = self.current.expanded_charts[column];
        let limit = if expanded { list.len() } else { 5 };
        let bars = ranked_bars(
            id,
            p,
            fg,
            list.iter().take(limit).map(|(name, n)| {
                RankedItem::new(
                    format!("{id}/{name}"),
                    l.scope_label(name, language).to_owned(),
                    *n as u64,
                    name.clone(),
                )
            }),
            cx.listener(move |this, name: &String, w, cx| {
                let mut f = ReviewFilter::default();
                if language {
                    f.scope.language = Some(name.clone());
                } else {
                    f.scope.platform = Some(name.clone());
                }
                this.drill(f, w, cx);
            }),
        );
        surface(p)
            .flex_1()
            .child(
                row()
                    .gap(px(8.))
                    .child(section(title, p))
                    .child(badge(list.len().to_string(), fg))
                    .child(gap())
                    .when(list.len() > 5, |d| {
                        d.child(
                            link(
                                ("coverage", language as usize),
                                if expanded {
                                    l.t("收起", "Less")
                                } else {
                                    l.t("展开", "All")
                                },
                                p,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.current.expanded_charts[column] = !expanded;
                                    cx.notify();
                                },
                            )),
                        )
                    }),
            )
            .child(bars)
            .when(list.is_empty(), |d| {
                d.child(paragraph(
                    l.t("评论未标注此信息。", "Not reported for these reviews."),
                    p,
                ))
            })
    }

    fn overview(
        &self,
        g: &Game,
        detail: &GameDetail,
        counts: &Counts,
        estimate: Estimate,
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let l = self.lang();
        let mut intro = vec![g.title.clone()];
        if let Some(v) = &g.developer {
            intro.push(format!("{}  {v}", l.t("开发", "Developer")));
        }
        if let Some(v) = &g.publisher {
            intro.push(format!("{}  {v}", l.t("发行", "Publisher")));
        }
        let tags = g
            .genres
            .iter()
            .map(|v| l.genre(v).to_owned())
            .chain(g.platforms.iter().cloned())
            .collect::<Vec<_>>();
        let mut facts = surface(p).child(section(l.t("外部基准", "External benchmarks"), p));
        let mut any = false;
        for (idx, b) in detail.external_baselines.iter().enumerate() {
            if matches!(b.source_platform.as_str(), "metacritic" | "rawg_metacritic") {
                continue;
            }
            any = true;
            let label = if b.source_platform == "opencritic" {
                "OpenCritic"
            } else {
                b.source_platform.as_str()
            };
            facts =
                facts.child(
                    row()
                        .w_full()
                        .gap(px(9.))
                        .child(bold(label.to_owned(), 15., p.ink).truncate())
                        .child(gap())
                        .child(number(score(b.external_score), 23., p.card[1]))
                        .children(b.source_url.as_ref().and_then(|url| {
                            external(("baseline", idx), l.t("来源", "Visit"), url, p)
                        })),
                );
            if let Some(n) = b.review_count {
                facts = facts.child(text(
                    format!("{} {}", grouped(n), l.t("条评论", "reviews")),
                    13.,
                    p.muted,
                ));
            }
            if let Some(n) = b.external_user_score {
                facts = facts.child(text(
                    format!("{}  {n:.1}", l.t("用户分", "Users"),),
                    13.,
                    p.muted,
                ));
            }
        }
        if !any {
            facts = facts.child(paragraph(
                l.t("暂无可比较的外部评分。", "No separate benchmark available."),
                p,
            ));
        }
        facts = facts
            .child(hairline(p))
            .child(text(
                l.t("外部分数不计入 IMS。", "Benchmarks do not enter IMS."),
                13.,
                p.muted,
            ))
            .child(gap())
            .child(
                row().child(
                    link(
                        "scoring-guide",
                        l.t("评分方法与数据来源", "Scoring and data sources"),
                        p,
                    )
                    .on_click(cx.listener(|this, _, w, cx| this.go(Route::Guide, w, cx))),
                ),
            );
        let hist = self.histogram(counts, g, p, cx);
        let pair = if self.narrow() {
            col().child(hist).child(facts)
        } else {
            row()
                .items_stretch()
                .child(hist.flex_1())
                .child(facts.w(relative(0.33)))
        };
        let body = col()
            .gap(px(15.))
            .child(self.score_strip(g, estimate, p))
            .child(pair.gap(px(15.)).w_full().flex_shrink_0())
            .child(
                row()
                    .w_full()
                    .items_start()
                    .gap(px(15.))
                    .flex_shrink_0()
                    .child(self.coverage(counts, true, p, cx))
                    .child(self.coverage(counts, false, p, cx)),
            )
            .when(
                !tags.is_empty()
                    || g.description.is_some()
                    || intro.len() > 1
                    || g.title.chars().count() > 34,
                |d| {
                    d.child(
                        surface(p)
                            .child(bold(intro.join("   ·   "), 15., p.ink).whitespace_normal())
                            .when(!tags.is_empty(), |d| {
                                d.child(
                                    row()
                                        .gap(px(7.))
                                        .flex_wrap()
                                        .children(tags.into_iter().map(|t| badge(t, p.blue))),
                                )
                            })
                            .when_some(g.description.clone(), |d, v| d.child(paragraph(v, p))),
                    )
                },
            );
        self.document(body, cx)
    }
}
