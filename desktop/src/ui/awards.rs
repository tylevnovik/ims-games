use super::*;
use crate::records::Season;

impl Client {
    fn change_year(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.current.season = index.min(self.catalog.seasons.len().saturating_sub(1));
        self.current.article.reset();
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn award_header(&self, season: &Season, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let index = self.current.season;
        let nav = |older: bool| {
            let (id, title, glyph, disabled) = if older {
                (
                    "older",
                    l.t("上一年", "Previous year"),
                    Icon::ChevronLeft,
                    index + 1 == self.catalog.seasons.len(),
                )
            } else {
                (
                    "newer",
                    l.t("下一年", "Next year"),
                    Icon::ChevronRight,
                    index == 0,
                )
            };
            probe(
                id,
                glyph_btn(id, glyph, title, false, p)
                    .when(disabled, |d| d.opacity(0.35).cursor_default())
                    .when(!disabled, |d| {
                        d.on_click(cx.listener(move |this, _, w, cx| {
                            this.change_year(
                                if older {
                                    index + 1
                                } else {
                                    index.saturating_sub(1)
                                },
                                w,
                                cx,
                            );
                        }))
                    }),
            )
        };
        let picker = Picker::new(
            "award-year",
            l.t("年份", "Year"),
            self.catalog
                .seasons
                .iter()
                .enumerate()
                .map(|(i, s)| Choice::new(s.year.to_string(), s.year == season.year, i))
                .collect(),
            cx.listener(|this, index: &usize, w, cx| this.change_year(*index, w, cx)),
        )
        .top_inset(60.);
        row()
            .w_full()
            .gap(px(10.))
            .flex_shrink_0()
            .pt(px(3.))
            .child(big(Route::Awards.title(l), 26., p.ink))
            .child(gap())
            .child(nav(true))
            .child(picker)
            .child(nav(false))
    }

    fn award_nominee(
        &self,
        year: u16,
        title: &str,
        slot: (usize, usize),
        winner: bool,
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let color = if winner { p.ink } else { p.muted };
        let size = if winner { 17. } else { 13. };
        let item = text(title.to_owned(), size, color)
            .whitespace_normal()
            .line_height(px(size * 1.42))
            .font_weight(if winner {
                FontWeight::BOLD
            } else {
                FontWeight::MEDIUM
            });
        let key = (year, title.to_owned());
        if let Some(&i) = self.catalog.award_games.get(&key) {
            let score = self.catalog.games[i].ims_weighted;
            let button = tap(("nominee", slot.0 * 100 + slot.1))
                .relative()
                .aria_label(title.to_owned())
                .w_full()
                .min_h(px(30.))
                .rounded(px(8.))
                .px(px(5.))
                .py(px(4.))
                .with_feedback(p.row_feedback().confined())
                .child(col().flex_1().gap(px(4.)).child(item).when(winner, |d| {
                    d.child(number(
                        format!("IMS   {}", super::common::score(score)),
                        15.,
                        score_color(score, p),
                    ))
                }))
                .child(icon(Icon::ChevronRight, 14., p.faint));
            probe(
                format!("award/{}/{}", slot.0, slot.1),
                button.on_click(cx.listener(move |this, _, w, cx| this.go(Route::Game(i), w, cx))),
            )
            .w_full()
        } else {
            col()
                .gap(px(4.))
                .w_full()
                .flex_shrink_0()
                .p(px(5.))
                .child(item)
                .child(text(
                    self.lang().t("暂无匹配评分", "No matching score"),
                    12.,
                    p.faint,
                ))
        }
    }

    fn ceremonies(&self, season: &Season, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let items = season.awards.iter().enumerate().map(|(index, a)| {
            let accent = p.card[[1, 2, 0][index % 3]];
            surface(p)
                .flex_1()
                .p(px(if self.narrow() { 12. } else { 16. }))
                .gap(px(7.))
                .child(
                    row()
                        .gap(px(8.))
                        .px(px(5.))
                        .child(icon(Icon::Award, 18., accent))
                        .child(bold(a.show.clone(), 15., accent))
                        .child(gap())
                        .child(text(l.t("获奖作品", "Winner"), 12.5, p.muted)),
                )
                .child(self.award_nominee(season.year, &a.winner, (index, 0), true, p, cx))
                .child(hairline(p))
                .child(text(l.t("同届提名", "Nominees"), 12., p.faint).ml(px(5.)))
                .children(a.nominees.iter().enumerate().map(|(n, title)| {
                    self.award_nominee(season.year, title, (index, n + 1), false, p, cx)
                }))
        });
        row()
            .w_full()
            .items_stretch()
            .gap(px(if self.narrow() { 9. } else { 15. }))
            .flex_shrink_0()
            .children(items)
    }

    fn season_chart(&self, season: &Season, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let games = self
            .catalog
            .ranked
            .iter()
            .copied()
            .filter(|&i| self.catalog.games[i].release_year == Some(season.year))
            .take(10)
            .collect::<Vec<_>>();
        let heading = row()
            .gap(px(10.))
            .mb(px(10.))
            .child(section(l.t("IMS 年度前十", "IMS top ten"), p))
            .child(gap())
            .child(text(
                l.t(
                    "按加权分排名，至少 75 条评论",
                    "Weighted score · at least 75 reviews",
                ),
                12.,
                p.muted,
            ));
        surface(p)
            .gap(px(3.))
            .child(heading)
            .when(games.is_empty(), |d| {
                d.child(paragraph(
                    l.t(
                        "本年度没有符合条件的游戏。",
                        "No qualifying games this year.",
                    ),
                    p,
                ))
            })
            .children(games.into_iter().enumerate().map(|(rank, i)| {
                let g = &self.catalog.games[i];
                let wins = season
                    .awards
                    .iter()
                    .filter(|a| {
                        self.catalog
                            .award_games
                            .get(&(season.year, a.winner.clone()))
                            == Some(&i)
                    })
                    .map(|a| a.show.clone())
                    .collect::<Vec<_>>();
                let won = !wins.is_empty();
                tap((ElementId::from("goty-chart"), g.game_id.clone()))
                    .w_full()
                    .relative()
                    .aria_label(g.title.clone())
                    .px(px(11.))
                    .h(px(44.))
                    .rounded(px(10.))
                    .gap(px(12.))
                    .when(won, |d| d.bg(tint(p.amber, 17)))
                    .with_feedback(p.row_feedback().confined())
                    .child(
                        number(
                            format!("{:02}", rank + 1),
                            14.,
                            if won { p.amber } else { p.muted },
                        )
                        .w(px(28.)),
                    )
                    .child(bold(g.title.clone(), 14., p.ink).flex_1().truncate())
                    .when(won, |d| d.child(badge(wins.join(" · "), p.amber)))
                    .child(
                        number(grouped(g.review_count), 13., p.muted)
                            .w(px(62.))
                            .text_right(),
                    )
                    .child(
                        number(score(g.ims_weighted), 17., p.blue)
                            .w(px(62.))
                            .text_right(),
                    )
                    .on_click(cx.listener(move |this, _, w, cx| this.go(Route::Game(i), w, cx)))
            }))
    }

    pub(super) fn awards(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let Some(season) = self.catalog.seasons.get(self.current.season) else {
            return self.no_results(p, cx);
        };
        let mut counts = std::collections::BTreeMap::new();
        for a in &season.awards {
            let name = self
                .catalog
                .award_games
                .get(&(season.year, a.winner.clone()))
                .map(|&i| &self.catalog.games[i].title)
                .unwrap_or(&a.winner);
            counts
                .entry(name)
                .or_insert_with(Vec::new)
                .push(a.show.as_str());
        }
        let choice = counts
            .iter()
            .max_by_key(|(_, wins)| wins.len())
            .filter(|(_, wins)| wins.len() > 1);
        let (label, value) = if let Some((name, awards)) = choice {
            (
                if awards.len() == 3 {
                    l.t("三奖共识", "Triple winner")
                } else {
                    l.t("多奖共识", "Shared winner")
                },
                name.to_string(),
            )
        } else {
            (
                l.t("各有选择", "Split decision"),
                l.t(
                    "本届各奖项由不同作品获得",
                    "Different winners across the three awards",
                )
                .to_string(),
            )
        };
        let hero = col()
            .w_full()
            .relative()
            .h(px(112.))
            .rounded(px(16.))
            .flex_shrink_0()
            .justify_center()
            .bg(rgb(0x241936))
            .children(self.art.peaks.clone().map(|image| {
                img(image)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(16.))
            }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(16.))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(rgba(0x29193ef7), 0.),
                        linear_color_stop(rgba(0x29193e18), 0.95),
                    )),
            )
            .child(
                col()
                    .relative()
                    .px(px(23.))
                    .gap(px(7.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(icon(Icon::Trophy, 16., 0xffdfac))
                            .child(bold(
                                format!("{}   /   {label}", season.year),
                                14.,
                                0xffdfac,
                            )),
                    )
                    .child(big(value, if self.narrow() { 21. } else { 25. }, 0xfffcf3).truncate()),
            );
        let body = col()
            .gap(px(14.))
            .child(hero)
            .child(self.ceremonies(season, p, cx))
            .child(self.season_chart(season, p, cx));
        col()
            .flex_1()
            .gap(px(13.))
            .child(self.award_header(season, p, cx))
            .child(self.document(body, cx))
    }
}
