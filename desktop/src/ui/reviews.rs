use super::browse::field_title;
use super::*;
use crate::review::{Estimate, bucket};
use gpui_liquid_glass::{Switch, surfaces::search_field};

const PAGE_SIZE: usize = 20;

impl Client {
    fn scope_pickers(&self, counts: &Counts, personal: bool, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let f = if personal {
            &self.current.lens.scope
        } else {
            &self.current.reviews.scope
        };
        let all = l.t("全部", "All");
        let picker = |language: bool| {
            let (values, current, id, label) = if language {
                (
                    &counts.languages,
                    &f.language,
                    "lang",
                    l.t("语言", "Language"),
                )
            } else {
                (
                    &counts.platforms,
                    &f.platform,
                    "platform",
                    l.t("平台", "Platform"),
                )
            };
            let choices = std::iter::once(Choice::new(all, current.is_none(), None))
                .chain(values.iter().map(|(name, n)| {
                    Choice::new(
                        format!("{}  ·  {n}", l.scope_label(name, language)),
                        Some(name) == current.as_ref(),
                        Some(name.clone()),
                    )
                }))
                .collect();
            Picker::new(
                format!("review-{personal}-{id}"),
                label,
                choices,
                cx.listener(move |this, v: &Option<String>, w, cx| {
                    let scope = if personal {
                        &mut this.current.lens.scope
                    } else {
                        &mut this.current.reviews.scope
                    };
                    if language {
                        scope.language = v.clone();
                    } else {
                        scope.platform = v.clone();
                    }
                    if !personal {
                        this.refresh(cx);
                    } else {
                        cx.notify();
                    }
                    w.focus(&this.focus, cx);
                }),
            )
            .probe(match (personal, language) {
                (true, true) => "trial-language",
                (true, false) => "trial-platform",
                (false, true) => "filter-language",
                (false, false) => "filter-platform",
            })
            .track_scroll(&self.current.article.scroll)
            .top_inset(61.)
        };
        row()
            .flex_wrap()
            .gap(px(8.))
            .child(picker(true))
            .child(picker(false))
    }

    fn page_button(&self, next: bool, n: usize, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let (id, label, icon, disabled) = if next {
            (
                "next-reviews",
                l.t("下一页", "Next page"),
                Icon::ChevronRight,
                self.current.page + 1 >= n,
            )
        } else {
            (
                "prev-reviews",
                l.t("上一页", "Previous page"),
                Icon::ChevronLeft,
                self.current.page == 0,
            )
        };
        probe(
            id,
            glyph_btn(id, icon, label, false, p)
                .when(disabled, |d| d.opacity(0.35).cursor_default())
                .when(!disabled, |d| {
                    d.on_click(cx.listener(move |this, _, w, cx| {
                        if next {
                            this.current.page += 1;
                        } else {
                            this.current.page = this.current.page.saturating_sub(1);
                        }
                        this.current.article.reset();
                        this.current.expanded = None;
                        w.focus(&this.focus, cx);
                        cx.notify();
                    }))
                }),
        )
    }

    fn review_columns(&self) -> Vec<(Field, f32)> {
        let mut v = vec![(Field::Title, 0.)];
        if self.area() > 792. {
            v.push((Field::Raw, 75.));
        }
        v.extend([
            (Field::Weighted, 78.),
            (Field::Weight, 78.),
            (Field::Language, 88.),
        ]);
        if self.area() > 744. {
            v.push((Field::Platform, 117.));
        }
        v.push((Field::Date, 106.));
        v
    }

    fn review_header(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let sort = self.current.reviews.sort;
        row()
            .h(px(36.))
            .flex_shrink_0()
            .w_full()
            .px(px(9.))
            .gap(px(6.))
            .children(self.review_columns().into_iter().map(|(field, width)| {
                let label = match field {
                    Field::Title => l.t("评分媒体", "Publication"),
                    Field::Weighted => l.t("评分", "Score"),
                    Field::Raw => l.t("原分", "Original"),
                    _ => field_title(field, l),
                };
                let on = sort.field == field;
                let color = if on { p.blue } else { p.muted };
                tap(("sort-review", field as usize))
                    .relative()
                    .aria_label(label)
                    .h(px(31.))
                    .gap(px(4.))
                    .rounded(px(8.))
                    .when_else(
                        width == 0.,
                        |d| d.flex_1(),
                        |d| d.w(px(width)).justify_end().flex_shrink_0(),
                    )
                    .with_feedback(p.row_feedback().confined())
                    .child(bold(label, 12.5, color))
                    .child(icon(
                        if on {
                            if sort.ascending {
                                Icon::ArrowUp
                            } else {
                                Icon::ArrowDown
                            }
                        } else {
                            Icon::ArrowUpDown
                        },
                        12.,
                        color,
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.current.reviews.sort.toggle(field);
                        this.refresh(cx);
                    }))
            }))
            .child(div().w(px(20.)))
    }

    fn review_row(&self, idx: usize, r: &Review, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let name = r.source_name.as_deref().unwrap_or("—").to_string();
        let expanded = self.current.expanded == Some(idx);
        let row_button = tap(("review", idx))
            .relative()
            .w_full()
            .px(px(9.))
            .h(px(43.))
            .gap(px(6.))
            .rounded(px(9.))
            .aria_label(format!("{} · {}", name, score(r.score)))
            .when(expanded, |d| d.bg(rgb(p.selected)))
            .with_feedback(p.row_feedback().confined())
            .children(self.review_columns().into_iter().map(|(field, width)| {
                if field == Field::Title {
                    return bold(name.clone(), 14., p.ink).truncate().flex_1();
                }
                let value = match field {
                    Field::Raw => score(r.raw_score),
                    Field::Weight => weight(r.weight),
                    Field::Language => l
                        .review_language(r.language.as_deref().unwrap_or(""))
                        .to_owned(),
                    Field::Platform => crate::review::platforms(r)
                        .map(|v| l.scope_label(v, false))
                        .collect::<Vec<_>>()
                        .join(" / "),
                    Field::Date => date(r.date.as_deref()),
                    _ => score(r.score),
                };
                let cell = if field == Field::Weighted {
                    number(value, 16., score_color(r.score, p))
                } else {
                    text(value, 13., p.muted)
                };
                cell.w(px(width)).flex_shrink_0().text_right().truncate()
            }))
            .child(icon(
                if expanded {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                },
                16.,
                p.muted,
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.current.expanded = (!expanded).then_some(idx);
                cx.notify();
            }));
        let line = col()
            .w_full()
            .flex_shrink_0()
            .border_b_1()
            .border_color(rgb(p.divider))
            .child(probe(format!("review/{idx}"), row_button).w_full());
        if !expanded {
            return line;
        }
        let source = self.catalog.by_source.get(&name).copied();
        let mut panel = col().p(px(13.)).gap(px(9.)).w_full().flex_shrink_0().child(
            row()
                .gap(px(6.))
                .flex_wrap()
                .child(bold(name, 14., p.ink))
                .when_some(source, |d, i| {
                    d.child(probe(
                        "open-outlet",
                        link("outlet", l.t("媒体档案", "Publication"), p).on_click(
                            cx.listener(move |this, _, w, cx| this.go(Route::Source(i), w, cx)),
                        ),
                    ))
                })
                .children(r.url.as_ref().and_then(|url| {
                    external("review-url", l.t("阅读原文", "Original review"), url, p)
                })),
        );
        let mut metadata = Vec::new();
        if let Some(reviewer) = &r.reviewer {
            metadata.push(reviewer.clone());
        }
        if let Some(value) = r.raw_score {
            metadata.push(format!("{}  {value}", l.t("原分", "Original")));
        }
        metadata.push(
            crate::review::platforms(r)
                .map(|v| l.scope_label(v, false))
                .collect::<Vec<_>>()
                .join(" / "),
        );
        if let Some(language) = &r.language {
            metadata.push(language.to_owned());
        }
        if !metadata.is_empty() {
            panel = panel.child(text(metadata.join("   ·   "), 13., p.muted).whitespace_normal());
        }
        for (label, value) in [
            (l.t("摘要", "Summary"), &r.summary),
            (l.t("优点", "Strengths"), &r.positive_points),
            (l.t("不足", "Weaknesses"), &r.negative_points),
            (l.t("全局权重", "Global weight"), &r.weight_explanation),
        ] {
            if let Some(v) = value
                && !v.trim().is_empty()
            {
                panel = panel.child(paragraph(format!("{label}    {v}"), p));
            }
        }
        line.child(panel)
    }

    pub(super) fn review_table(
        &self,
        detail: &GameDetail,
        counts: &Counts,
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let l = self.lang();
        let count = self.current.rows.len();
        let pages = count.div_ceil(PAGE_SIZE).max(1);
        let page = self.current.page.min(pages - 1);
        let filters = row()
            .gap(px(9.))
            .flex_shrink_0()
            .flex_wrap()
            .child(
                div()
                    .w(px(if self.narrow() { 175. } else { 232. }))
                    .bg(rgb(p.sheet))
                    .rounded(px(17.))
                    .child(search_field(p, &self.query)),
            )
            .child(self.scope_pickers(counts, false, cx))
            .when_some(self.current.reviews.bin, |d, i| {
                d.child(badge(bucket(i), p.blue))
            })
            .child(probe(
                "reset-review",
                glyph_btn(
                    "reset-reviews",
                    Icon::RotateCcw,
                    l.t("清除评论筛选", "Reset reviews"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, w, cx| this.reset(w, cx))),
            ));
        let totals = row()
            .w_full()
            .flex_shrink_0()
            .gap(px(9.))
            .child(bold(
                format!(
                    "{} / {} {}",
                    grouped(count),
                    grouped(detail.reviews.len()),
                    l.t("条评论", "reviews")
                ),
                14.,
                p.ink,
            ))
            .child(
                text(
                    l.t("点击行查看原文与权重", "Select a row for details"),
                    12.5,
                    p.muted,
                )
                .truncate(),
            )
            .child(gap())
            .child(self.page_button(false, pages, p, cx))
            .child(number(format!("{} / {}", page + 1, pages), 14., p.ink))
            .child(self.page_button(true, pages, p, cx));
        let body = col().flex_1().gap(px(9.)).child(filters).child(totals);
        if count == 0 {
            return body.child(self.no_results(p, cx));
        }
        let rows = surface(p)
            .p(px(12.))
            .gap_0()
            .child(self.review_header(p, cx))
            .child(hairline(p))
            .children(
                self.current
                    .rows
                    .iter()
                    .skip(page * PAGE_SIZE)
                    .take(PAGE_SIZE)
                    .map(|&i| self.review_row(i, &detail.reviews[i], p, cx)),
            );
        body.child(self.document(rows, cx))
    }

    pub(super) fn personal(
        &self,
        g: &Game,
        counts: &Counts,
        estimate: Estimate,
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let l = self.lang();
        let lens = &self.current.lens;
        let summary = row()
            .w_full()
            .flex_shrink_0()
            .p(px(16.))
            .gap(px(14.))
            .bg(rgb(p.selected))
            .rounded(px(15.))
            .child(
                col()
                    .gap(px(4.))
                    .child(bold(l.t("我的试算", "My estimate"), 13., p.blue))
                    .child(number(score(estimate.score), 32., p.blue)),
            )
            .child(
                col()
                    .gap(px(3.))
                    .flex_1()
                    .child(
                        bold(
                            format!(
                                "{} {}   ·   {} {}",
                                estimate.count,
                                l.t("条参与计算", "included"),
                                estimate.outliers,
                                l.t("条异常值", "outliers")
                            ),
                            14.,
                            p.ink,
                        )
                        .truncate(),
                    )
                    .child(
                        text(
                            format!(
                                "IMS  {}     /     {}  {}",
                                score(g.ims_weighted),
                                l.t("已排除媒体", "Excluded outlets"),
                                lens.excluded.len()
                            ),
                            13.,
                            p.muted,
                        )
                        .truncate(),
                    ),
            )
            .child(probe(
                "reset-lens",
                chip(
                    "reset-lens",
                    Icon::RotateCcw,
                    l.t("恢复默认", "Reset"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, w, cx| {
                    this.current.lens = Lens::default();
                    this.current.outlet_query.clear();
                    this.current.article.reset();
                    this.sync_query(w, cx);
                    cx.notify();
                })),
            ));
        let switches = [
            ("trim", l.t("剔除异常值", "Trim outliers"), lens.trim),
            (
                "large",
                l.t("千条及以上 × 0.8", "1,000+ ratings × 0.8"),
                lens.lower_large,
            ),
            (
                "small",
                l.t("不足百条 × 1.1", "1–99 ratings × 1.1"),
                lens.raise_small,
            ),
        ];
        let explanation = l.t(
            "试算采用评论中的媒体全局权重，按媒体历史评分数分组。至少 4 条评分时，\
             可剔除四分位距 1.5 倍以外的异常值。试算只影响当前详情，可能与使用类型、\
             平台权重的 IMS 加权分不同。",
            "Uses each publication’s global weight and lifetime rating count. With at \
             least four ratings, trim values outside the 1.5 × IQR fences. This local \
             estimate can differ from the genre and platform weights used by IMS.",
        );
        let panel = surface(p)
            .child(
                row()
                    .flex_wrap()
                    .gap(px(12.))
                    .child(section(l.t("样本与权重", "Sample and weights"), p))
                    .child(gap())
                    .child(self.scope_pickers(counts, true, cx)),
            )
            .child(
                row()
                    .gap(px(17.))
                    .flex_wrap()
                    .children(
                        switches
                            .into_iter()
                            .enumerate()
                            .map(|(i, (id, label, on))| {
                                Switch::new(
                                    id,
                                    label,
                                    on,
                                    cx.listener(move |this, _, _, cx| {
                                        let lens = &mut this.current.lens;
                                        let v = match i {
                                            0 => &mut lens.trim,
                                            1 => &mut lens.lower_large,
                                            _ => &mut lens.raise_small,
                                        };
                                        *v = !*v;
                                        cx.notify();
                                    }),
                                )
                            }),
                    ),
            )
            .child(paragraph(explanation, p));
        let q = crate::catalog::normalize(&self.current.outlet_query);
        let outlets = counts
            .outlets
            .iter()
            .enumerate()
            .filter(|(_, s)| q.is_empty() || crate::catalog::normalize(s).contains(&q));
        let list = surface(p)
            .child(
                row()
                    .gap(px(10.))
                    .child(section(l.t("参与试算的媒体", "Included publications"), p))
                    .child(badge(
                        format!(
                            "{} / {}",
                            counts.outlets.len().saturating_sub(lens.excluded.len()),
                            counts.outlets.len()
                        ),
                        p.blue,
                    )),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(if self.narrow() { 2 } else { 3 })
                    .gap(px(7.))
                    .w_full()
                    .children(outlets.map(|(n, s)| {
                        let active = !lens.excluded.contains(s);
                        let name = s.clone();
                        let label = s.clone();
                        let button = tap(("outlet", n))
                            .relative()
                            .aria_label(s.clone())
                            .aria_selected(active)
                            .w_full()
                            .h(px(34.))
                            .rounded(px(9.))
                            .gap(px(8.))
                            .px(px(9.))
                            .bg(rgb(if active { p.soft } else { p.sheet }))
                            .with_feedback(p.row_feedback().confined())
                            .child(icon(
                                if active {
                                    Icon::CircleCheck
                                } else {
                                    Icon::Circle
                                },
                                16.,
                                if active { p.blue } else { p.faint },
                            ))
                            .child(
                                text(s.clone(), 13., if active { p.ink } else { p.muted })
                                    .truncate(),
                            )
                            .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let excluded = &mut this.current.lens.excluded;
                                if !excluded.remove(&name) {
                                    excluded.insert(name.clone());
                                }
                                cx.notify();
                            }));
                        probe(format!("outlet/{n}"), button).min_w_0()
                    })),
            )
            .when(
                !counts
                    .outlets
                    .iter()
                    .any(|name| crate::catalog::normalize(name).contains(&q)),
                |d| d.child(paragraph(l.t("未找到媒体", "No publications found"), p)),
            );
        col()
            .flex_1()
            .gap(px(13.))
            .child(summary)
            .child(self.document(col().gap(px(14.)).child(panel).child(list), cx))
    }
}
