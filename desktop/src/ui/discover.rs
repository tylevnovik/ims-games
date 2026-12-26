use super::*;

impl Client {
    fn spotlight(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let items = &self.catalog.ranked[..self.catalog.ranked.len().min(5)];
        if items.is_empty() {
            return paragraph(
                l.t(
                    "暂无符合榜单条件的游戏。",
                    "No games qualify for the ranking.",
                ),
                p,
            );
        }
        let count = items.len();
        let slide = self.current.slide % count;
        let i = items[slide];
        let g = &self.catalog.games[i];
        let narrow = self.narrow();
        let fg = 0xf3fff9;
        let accent = 0x79f4cf;
        let h = if narrow || self.height < 715. {
            211.
        } else {
            251.
        };
        let browse = |next: bool| {
            let (id, label, ico) = if next {
                ("next", l.t("下一款", "Next game"), Icon::ChevronRight)
            } else {
                (
                    "previous",
                    l.t("上一款", "Previous game"),
                    Icon::ChevronLeft,
                )
            };
            probe(
                id,
                tap(id)
                    .aria_label(label)
                    .size(px(34.))
                    .justify_center()
                    .rounded_full()
                    .bg(rgba(0x0b1b34ad))
                    .border_1()
                    .border_color(rgba(0xffffff60))
                    .hover(|d| d.bg(rgba(0x254968ff)))
                    .child(icon(ico, 17., fg))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.current.slide = (slide + if next { 1 } else { count - 1 }) % count;
                        cx.notify();
                    })),
            )
        };
        let heading = row()
            .gap(px(8.))
            .child(icon(Icon::Trophy, 16., 0xffce89))
            .child(bold(
                format!("{}   /   {:02}", l.t("历史榜单", "ALL-TIME"), slide + 1),
                13.,
                0xffdfac,
            ));
        let mut info = col()
            .relative()
            .h_full()
            .justify_center()
            .gap(px(if narrow { 7. } else { 11. }))
            .w(relative(if narrow { 0.68 } else { 0.65 }))
            .pl(px(if narrow { 24. } else { 33. }))
            .child(heading)
            .child(
                big(
                    g.title.clone(),
                    if g.title.chars().count() > 28 {
                        26.
                    } else if narrow {
                        28.
                    } else {
                        36.
                    },
                    fg,
                )
                .truncate(),
            )
            .child(
                row()
                    .gap(px(10.))
                    .child(number(score(g.ims_weighted), 26., accent))
                    .child(bold(l.t("IMS 加权分", "IMS weighted"), 13., 0xc1e8e5))
                    .child(text(" / ", 13., 0x8ea9bd))
                    .child(text(year(g), 14., fg))
                    .child(dot(0x8ea9bd).size(px(3.)))
                    .child(text(
                        format!("{} {}", grouped(g.review_count), l.t("条评论", "reviews")),
                        14.,
                        fg,
                    )),
            );
        let cta = l.t("查看评分", "Explore scores");
        info = info.child(
            row()
                .mt(px(5.))
                .gap(px(10.))
                .child(probe(
                    "feature",
                    tap("featured")
                        .aria_label(cta)
                        .relative()
                        .rounded_full()
                        .px(px(19.))
                        .gap(px(11.))
                        .h(px(37.))
                        .bg(rgb(accent))
                        .hover(|s| s.bg(rgb(0xa3ffe4)))
                        .child(bold(cta, 14., 0x092a30))
                        .child(icon(Icon::ArrowRight, 16., 0x092a30))
                        .on_click(
                            cx.listener(move |this, _, w, cx| this.go(Route::Game(i), w, cx)),
                        ),
                ))
                .child(
                    tap("all-time")
                        .aria_label(l.t("完整榜单", "Full chart"))
                        .px(px(13.))
                        .h(px(37.))
                        .rounded_full()
                        .hover(|s| s.bg(rgba(0xffffff22)))
                        .child(bold(l.t("完整榜单", "Full chart"), 13., fg))
                        .on_click(cx.listener(|this, _, w, cx| this.go(Route::Greatest, w, cx))),
                ),
        );
        let pager = row()
            .absolute()
            .right(px(22.))
            .bottom(px(18.))
            .gap(px(7.))
            .child(
                row()
                    .gap(px(6.))
                    .px(px(10.))
                    .h(px(23.))
                    .rounded_full()
                    .bg(rgba(0x09182a99))
                    .children((0..count).map(|n| {
                        div()
                            .h(px(5.))
                            .w(px(if slide == n { 18. } else { 5. }))
                            .rounded_full()
                            .bg(if slide == n {
                                rgb(accent)
                            } else {
                                rgba(0xffffff99)
                            })
                    })),
            )
            .child(div().w(px(3.)))
            .child(browse(false))
            .child(browse(true));
        div()
            .relative()
            .w_full()
            .h(px(h))
            .flex_shrink_0()
            .rounded(px(21.))
            .bg(rgb(0x10243b))
            .children(self.art.orbit.clone().map(|image| {
                img(image)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(21.))
            }))
            .child(gpui_liquid_glass::motion::enter(("spotlight", slide), info))
            .when(count > 1, |d| d.child(pager))
    }

    fn rank_row(&self, rank: usize, i: usize, full: bool, p: Palette, cx: &Context<Self>) -> Div {
        let g = &self.catalog.games[i];
        let color = match rank {
            1 => p.amber,
            2 => p.card[1],
            3 => p.blue,
            _ => p.faint,
        };
        let label = g.title.clone();
        let id = g.game_id.clone();
        let score_fg = score_color(g.ims_weighted, p);
        let item = row()
            .id((ElementId::from("rank"), id.clone()))
            .role(Role::Button)
            .aria_label(label.clone())
            .relative()
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .focus_visible(|s| s.shadow(gpui_liquid_glass::components::focus_ring(p.blue)))
            .h(px(if full { 53. } else { 51. }))
            .w_full()
            .gap(px(11.))
            .px(px(8.))
            .rounded(px(10.))
            .with_feedback(p.row_feedback().confined())
            .child(
                row()
                    .size(px(29.))
                    .justify_center()
                    .flex_shrink_0()
                    .rounded(px(9.))
                    .when(rank <= 3, |d| d.bg(tint(color, 26)))
                    .child(number(format!("{rank:02}"), 15., color)),
            )
            .child(bold(label.clone(), 14.5, p.ink).flex_1().truncate())
            .child(number(year(g), 13., p.muted).w(px(40.)).flex_shrink_0())
            .when(full && !self.narrow(), |d| {
                d.child(
                    number(score(g.ims_raw), 14., p.muted)
                        .w(px(64.))
                        .text_right(),
                )
                .child(
                    number(score(g.ims_robust), 14., p.muted)
                        .w(px(71.))
                        .text_right(),
                )
                .child(
                    number(score(g.ims_calibrated), 14., p.muted)
                        .w(px(89.))
                        .text_right(),
                )
            })
            .when(full || self.area() > 955., |d| {
                d.child(
                    number(grouped(g.review_count), 14., p.muted)
                        .w(px(65.))
                        .text_right(),
                )
            })
            .child(
                number(score(g.ims_weighted), 18., score_fg)
                    .w(px(62.))
                    .text_right()
                    .flex_shrink_0(),
            )
            .when_else(
                full,
                |d| {
                    d.child(self.collection_button(i, true, true, p, cx))
                        .child(self.collection_button(i, false, true, p, cx))
                },
                |d| d.child(icon(Icon::ChevronRight, 14., p.faint)),
            )
            .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| this.go(Route::Game(i), w, cx)));
        let d = div()
            .w_full()
            .flex_shrink_0()
            .border_b_1()
            .border_color(rgb(p.divider));
        #[cfg(feature = "capture")]
        let d = d.on_children_prepainted(move |bounds, _, cx| {
            gpui_liquid_glass::capture::record(&format!("rank/{id}"), &bounds, cx)
        });
        d.child(item)
    }

    fn rank_table(&self, full: bool, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let header = |label: &'static str, width: f32| {
            text(label, 12., p.faint)
                .w(px(width))
                .flex_shrink_0()
                .text_right()
        };
        let labels = row()
            .h(px(30.))
            .px(px(8.))
            .gap(px(11.))
            .flex_shrink_0()
            .child(text("#", 12., p.faint).w(px(29.)).text_center())
            .child(text(l.t("游戏", "Game"), 12., p.faint).flex_1())
            .child(text(l.t("年份", "Year"), 12., p.faint).w(px(40.)))
            .when(full && !self.narrow(), |d| {
                d.child(header(l.t("原始分", "Raw"), 64.))
                    .child(header(l.t("稳健分", "Robust"), 71.))
                    .child(header(l.t("校准分", "Calibrated"), 89.))
            })
            .when(full || self.area() > 955., |d| {
                d.child(header(l.t("评论数", "Reviews"), 65.))
            })
            .child(header(l.t("加权分", "IMS"), 62.))
            .child(div().w(px(if full { 77. } else { 14. })));
        let title = row()
            .gap(px(7.))
            .px(px(6.))
            .mb(px(7.))
            .h(px(32.))
            .flex_shrink_0()
            .child(section(
                if full {
                    l.t("历史前 50 名", "All-time top 50")
                } else {
                    l.t("高分游戏", "Top rated")
                },
                p,
            ))
            .child(gap())
            .when(!full, |d| {
                d.child(
                    link("library-link", l.t("全部游戏", "Library"), p)
                        .on_click(cx.listener(|this, _, w, cx| this.go(Route::Library, w, cx))),
                )
            });
        surface(p)
            .gap_0()
            .px(px(13.))
            .pt(px(13.))
            .child(title)
            .child(labels)
            .child(hairline(p))
            .children(
                self.catalog
                    .ranked
                    .iter()
                    .take(if full { 50 } else { 10 })
                    .enumerate()
                    .map(|(rank, &i)| self.rank_row(rank + 1, i, full, p, cx)),
            )
            .when(self.catalog.ranked.is_empty(), |d| {
                d.child(paragraph(
                    l.t("没有符合条件的游戏。", "No qualifying games."),
                    p,
                ))
            })
    }

    fn season_card(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let Some(season) = self.catalog.seasons.first() else {
            return div();
        };
        let year = season.year;
        let title = format!("{}  {}", year, Route::Awards.title(l));
        let head = col()
            .relative()
            .w_full()
            .h(px(148.))
            .flex_shrink_0()
            .rounded(px(16.))
            .bg(rgb(0x352133))
            .children(self.art.peaks.clone().map(|image| {
                img(image)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(16.))
            }))
            .child(
                row()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(14.))
                    .px(px(17.))
                    .child(big(title, 20., 0xfff9e8))
                    .child(gap())
                    .child(icon(Icon::ArrowUpRight, 19., 0xfff9e8)),
            );
        let consensus = season.awards.first().filter(|first| {
            season.awards.len() > 1 && season.awards.iter().all(|a| a.winner == first.winner)
        });
        let body =
            tap("season")
                .w_full()
                .flex_col()
                .rounded(px(16.))
                .bg(rgb(p.sheet))
                .gap(px(4.))
                .aria_label(Route::Awards.title(l))
                .child(head)
                .child(
                    col()
                        .p(px(16.))
                        .w_full()
                        .gap(px(11.))
                        .when_some(consensus, |d, winner| {
                            d.child(
                                row()
                                    .gap(px(6.))
                                    .child(icon(Icon::Trophy, 14., p.amber))
                                    .child(bold(l.t("三奖共识", "Triple winner"), 12., p.amber)),
                            )
                            .child(big(winner.winner.clone(), 17., p.ink).truncate())
                            .child(
                                row().gap(px(7.)).children(
                                    season.awards.iter().enumerate().map(|(n, a)| {
                                        badge(a.show.clone(), p.card[[1, 2, 0][n % 3]])
                                    }),
                                ),
                            )
                        })
                        .children(
                            season
                                .awards
                                .iter()
                                .filter(|_| consensus.is_none())
                                .enumerate()
                                .map(|(n, a)| {
                                    row()
                                        .gap(px(8.))
                                        .child(
                                            bold(a.show.clone(), 12., p.card[(n + 1) % 4])
                                                .w(px(48.))
                                                .flex_shrink_0(),
                                        )
                                        .child(bold(a.winner.clone(), 13., p.ink).truncate())
                                }),
                        ),
                )
                .hover(|d| d.bg(rgb(p.hover)))
                .on_click(cx.listener(|this, _, w, cx| this.go(Route::Awards, w, cx)));
        probe("season-card", body).w_full()
    }

    fn summary(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let m = &self.catalog.meta;
        let stats = [
            (
                Icon::Gamepad2,
                l.t("游戏", "Games"),
                m.total_games,
                Route::Library,
            ),
            (
                Icon::MessagesSquare,
                l.t("评论", "Reviews"),
                m.total_reviews,
                Route::Guide,
            ),
            (
                Icon::Newspaper,
                l.t("媒体", "Publications"),
                m.total_sources,
                Route::Press,
            ),
        ];
        surface(p)
            .gap(px(8.))
            .child(section(l.t("收录概览", "In the index"), p))
            .children(
                stats
                    .into_iter()
                    .enumerate()
                    .map(|(i, (glyph, label, n, route))| {
                        tap(("overview", i))
                            .relative()
                            .rounded(px(10.))
                            .h(px(40.))
                            .w_full()
                            .px(px(5.))
                            .gap(px(11.))
                            .aria_label(label)
                            .with_feedback(p.row_feedback().confined())
                            .child(icon(glyph, 18., p.card[i]))
                            .child(text(label, 14., p.muted))
                            .child(gap())
                            .child(number(grouped(n), 21., p.ink))
                            .on_click(cx.listener(move |this, _, w, cx| this.go(route, w, cx)))
                    }),
            )
    }

    pub(super) fn discover(&self, p: Palette, cx: &Context<Self>) -> Div {
        let narrow = self.narrow();
        let board = self.rank_table(false, p, cx).flex_1();
        let side = col()
            .gap(px(17.))
            .when_else(
                !narrow,
                |d| d.w(relative(0.344)).flex_shrink_0(),
                |d| d.w_full(),
            )
            .child(self.season_card(p, cx))
            .child(self.summary(p, cx));
        let lower = if narrow {
            col().child(board.flex_none()).child(side)
        } else {
            row().items_start().child(board).child(side)
        };
        self.document(
            col()
                .gap(px(18.))
                .child(self.spotlight(p, cx))
                .child(lower.w_full().flex_shrink_0().gap(px(18.))),
            cx,
        )
    }

    pub(super) fn greatest(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let n = grouped(self.catalog.ranked.len());
        let rule = if l == Lang::Zh {
            format!(
                "共有 {n} 款游戏具备发行年份、IMS 加权分和至少 75 条评论。按未取整的加权分排名。"
            )
        } else {
            format!(
                "{n} games have a release year, an IMS weighted score and at least 75 reviews. Ranked before rounding."
            )
        };
        self.document(
            col()
                .gap(px(15.))
                .child(
                    row()
                        .gap(px(10.))
                        .child(icon(Icon::Trophy, 26., p.amber))
                        .child(big(l.t("历史榜单", "All-time ranking"), 26., p.ink)),
                )
                .child(paragraph(rule, p))
                .child(self.rank_table(true, p, cx)),
            cx,
        )
    }
}
