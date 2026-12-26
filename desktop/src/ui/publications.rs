use super::*;
use crate::{catalog::platform_name, review::descending};
use gpui_liquid_glass::{RankedItem, ranked_bars};
use std::collections::BTreeMap;

impl Client {
    fn topics(
        &self,
        coverage: &BTreeMap<String, usize>,
        genres: bool,
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let l = self.lang();
        let (label, id, color) = if genres {
            (l.t("常评类型", "Top genres"), "genres", p.blue)
        } else {
            (l.t("覆盖平台", "Platforms"), "systems", p.card[1])
        };
        let mut mapped = BTreeMap::<String, usize>::new();
        for (name, n) in coverage {
            if !readable(name) {
                continue;
            }
            let display = if genres {
                name.as_str()
            } else {
                platform_name(name)
            };
            *mapped.entry(display.into()).or_default() += n;
        }
        let topics = descending(mapped);
        let column = usize::from(genres);
        let expanded = self.current.expanded_charts[column];
        let limits = if expanded { topics.len() } else { 5 };
        let list = ranked_bars(
            id,
            p,
            color,
            topics.iter().take(limits).map(|(s, count)| {
                let label = if genres { l.genre(s) } else { s.as_str() };
                RankedItem::new(s.clone(), label.to_owned(), *count as u64, s.clone())
            }),
            cx.listener(move |this, name: &String, w, cx| {
                this.go(Route::Library, w, cx);
                if genres {
                    this.current.filters.genre = Some(name.clone());
                } else {
                    this.current.filters.platform = Some(name.clone());
                }
                this.refresh(cx);
            }),
        );
        surface(p)
            .flex_1()
            .child(
                row()
                    .gap(px(9.))
                    .child(section(label, p))
                    .child(badge(topics.len().to_string(), color))
                    .child(gap())
                    .when(topics.len() > 5, |d| {
                        d.child(
                            link(
                                ("more-topics", genres as usize),
                                if expanded {
                                    l.t("收起", "Less")
                                } else {
                                    l.t("展开", "More")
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
            .child(list)
            .when(topics.is_empty(), |d| {
                d.child(paragraph(
                    l.t("暂无可用的分类数据。", "No categories available."),
                    p,
                ))
            })
    }

    fn recent(&self, data: &SourceDetail, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        surface(p)
            .gap(px(4.))
            .child(
                row()
                    .gap(px(9.))
                    .mb(px(8.))
                    .child(section(l.t("近期评论", "Recent reviews"), p))
                    .child(badge(data.recent_reviews.len().to_string(), p.blue)),
            )
            .when(data.recent_reviews.is_empty(), |d| {
                d.child(paragraph(l.t("暂无评论。", "No reviews."), p))
            })
            .children(data.recent_reviews.iter().enumerate().map(|(n, r)| {
                let title = if let Some(&index) = self.catalog.by_id.get(&r.game_id) {
                    probe(
                        format!("recent/{n}"),
                        self.game_link(("recent", n), index, p, cx)
                            .w_full()
                            .h(px(36.))
                            .px(px(6.))
                            .hover(|d| d.bg(rgb(p.hover))),
                    )
                    .flex_1()
                    .min_w_0()
                } else {
                    text(r.game_title.clone(), 14., p.muted).flex_1().truncate()
                };
                row()
                    .gap(px(13.))
                    .h(px(42.))
                    .border_b_1()
                    .border_color(rgb(p.divider))
                    .flex_shrink_0()
                    .child(title)
                    .child(number(score(r.score), 16., score_color(r.score, p)))
                    .child(
                        text(date(r.date.as_deref()), 13., p.muted)
                            .w(px(90.))
                            .text_right(),
                    )
                    .child(row().w(px(80.)).justify_end().children(
                        r.url.as_ref().and_then(|url| {
                            external(("original", n), l.t("原文", "Review"), url, p)
                        }),
                    ))
            }))
    }

    fn weights(&self, data: &SourceDetail, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        surface(p)
            .gap(px(8.))
            .child(section(l.t("权重记录", "Weight records"), p))
            .child(paragraph(
                l.t(
                    "以下为网站提供的最多 10 条记录。点击可查看权重说明。",
                    "Up to ten published records. Select one for the weight explanation.",
                ),
                p,
            ))
            .child(
                row()
                    .px(px(8.))
                    .gap(px(10.))
                    .child(text(l.t("适用场景", "Context"), 13., p.muted).flex_1())
                    .children(
                        [
                            l.t("基础权重", "Base"),
                            l.t("上下文权重", "Contextual"),
                            l.t("置信度", "Confidence"),
                        ]
                        .into_iter()
                        .map(|s| text(s, 12., p.muted).w(px(100.)).text_right()),
                    )
                    .child(div().w(px(16.))),
            )
            .when(data.weights.records.is_empty(), |d| {
                d.child(paragraph(
                    l.t("此媒体没有已发布的权重记录。", "No published weights."),
                    p,
                ))
            })
            .children(data.weights.records.iter().enumerate().map(|(idx, r)| {
                let expanded = self.current.expanded == Some(idx);
                let mut tags = vec![];
                if let Some(g) = &r.genre {
                    tags.push(if readable(g) {
                        l.genre(g).to_owned()
                    } else {
                        l.t("未命名类型", "Unnamed genre").to_owned()
                    });
                }
                if let Some(v) = &r.platform {
                    tags.push(platform_name(v).to_owned());
                }
                let name = if tags.is_empty() {
                    l.t("全局", "Global").to_owned()
                } else {
                    tags.join(" · ")
                };
                let line = tap(("weight", idx))
                    .relative()
                    .w_full()
                    .h(px(35.))
                    .rounded(px(8.))
                    .gap(px(10.))
                    .px(px(8.))
                    .aria_label(name.clone())
                    .with_feedback(p.row_feedback().confined())
                    .child(bold(name, 14., p.ink).flex_1().truncate())
                    .children(
                        [r.base_weight, r.context_weight, r.confidence]
                            .into_iter()
                            .enumerate()
                            .map(|(i, n)| {
                                number(weight(n), 14., if i == 1 { p.blue } else { p.ink })
                                    .w(px(100.))
                                    .text_right()
                            }),
                    )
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
                col()
                    .flex_shrink_0()
                    .gap(px(6.))
                    .child(line)
                    .when(expanded, |d| {
                        d.child(paragraph(
                            r.explanation
                                .as_deref()
                                .unwrap_or(l.t("无附加说明。", "No explanation provided."))
                                .to_owned(),
                            p,
                        ))
                    })
            }))
    }

    pub(super) fn publication(&self, i: usize, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let s = &self.catalog.sources[i];
        let Some(data) = &self.current.source else {
            return div();
        };
        let kind = s.source_type.as_deref().map(|v| {
            if v == "media" {
                l.t("媒体", "Media")
            } else {
                v
            }
        });
        let meta = [
            kind,
            s.language.as_deref().map(|v| l.review_language(v)),
            s.country_region.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("   ·   ");
        let header = row()
            .w_full()
            .gap(px(12.))
            .flex_shrink_0()
            .child(
                col()
                    .flex_1()
                    .gap(px(4.))
                    .child(big(s.name.clone(), 27., p.ink).whitespace_normal())
                    .child(text(meta, 13., p.muted)),
            )
            .children(external(
                "web-outlet",
                l.t("网页版", "Web page"),
                &format!("{WEBSITE}/sources/detail?id={}", s.source_id),
                p,
            ));
        let m = &data.metrics;
        let metrics = [
            (l.t("评分数", "Ratings"), grouped(s.review_count)),
            (l.t("平均分", "Mean"), score(s.mean_score)),
            (l.t("标准差", "Std. dev."), score(m.score_std)),
            (
                l.t("评分偏差", "Bias"),
                m.score_bias
                    .map(|v| format!("{v:+.1}"))
                    .unwrap_or_else(|| "—".into()),
            ),
            (l.t("区分度", "Separation"), weight(m.discrimination_power)),
            (l.t("平均权重", "Mean weight"), weight(s.base_weight)),
        ];
        let stats = div()
            .grid()
            .grid_cols(if self.narrow() { 3 } else { 6 })
            .gap(px(10.))
            .w_full()
            .flex_shrink_0()
            .children(metrics.into_iter().enumerate().map(|(j, (label, value))| {
                col()
                    .p(px(13.))
                    .gap(px(5.))
                    .bg(rgb(p.sheet))
                    .rounded(px(14.))
                    .child(text(label, 13., p.muted).truncate())
                    .child(number(
                        value,
                        24.,
                        if j == 1 || j == 5 { p.blue } else { p.ink },
                    ))
            }));
        let hint = l.t(
            "覆盖量按这家媒体评论过的游戏统计。选择类型或平台可浏览整个游戏库中的同类作品。",
            "Coverage counts games reviewed by this outlet. Choose a genre or platform \
             to explore that category across the entire library.",
        );
        let body = col()
            .gap(px(15.))
            .child(header)
            .child(stats)
            .child(
                row()
                    .gap(px(14.))
                    .w_full()
                    .items_start()
                    .flex_shrink_0()
                    .child(self.topics(&data.genre_coverage, true, p, cx))
                    .child(self.topics(&data.platform_coverage, false, p, cx)),
            )
            .child(text(hint, 12.5, p.muted).whitespace_normal())
            .child(self.recent(data, p, cx))
            .child(self.weights(data, p, cx));
        self.document(body, cx)
    }
}
