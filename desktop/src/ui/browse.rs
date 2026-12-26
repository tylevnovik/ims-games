use super::*;
use gpui_liquid_glass::{Switch, components::focus_ring, gpui::component::scroll::Scrollbar};

pub(super) fn field_title(field: Field, l: Lang) -> &'static str {
    match field {
        Field::Title => l.t("名称", "Name"),
        Field::Count => l.t("评论数", "Reviews"),
        Field::Year => l.t("年份", "Year"),
        Field::Language => l.t("语言", "Language"),
        Field::Region => l.t("地区", "Region"),
        Field::Kind => l.t("类型", "Type"),
        Field::Mean => l.t("均分", "Mean"),
        Field::Weight => l.t("权重", "Weight"),
        Field::Weighted => l.t("加权分", "Weighted"),
        Field::Raw => l.t("原始分", "Raw"),
        Field::Robust => l.t("稳健分", "Robust"),
        Field::Calibrated => l.t("校准分", "Calibrated"),
        Field::Date => l.t("日期", "Date"),
        Field::Platform => l.t("平台", "Platform"),
    }
}

fn columns(area: f32, press: bool, c: &Catalog, sort: Field) -> Vec<(Field, f32)> {
    let mut fields = vec![(Field::Title, 0.)];
    if press {
        if area > 815. && c.varied_source_types {
            fields.push((Field::Kind, 94.));
        }
        if area > 815. && c.has_regions {
            fields.push((Field::Region, 90.));
        }
        fields.extend([
            (Field::Language, 102.),
            (Field::Count, if area > 815. { 188. } else { 107. }),
            (Field::Mean, 86.),
            (Field::Weight, 96.),
        ]);
    } else {
        fields.push((Field::Year, 76.));
        // Always keep the score being sorted visible, even at minimum width.
        let secondary = matches!(sort, Field::Raw | Field::Robust | Field::Calibrated);
        if area > 905. {
            fields.extend([
                (Field::Raw, 82.),
                (Field::Robust, 86.),
                (Field::Calibrated, 98.),
            ]);
        } else if area > 760. {
            fields.push((if secondary { sort } else { Field::Raw }, 98.));
        }
        let main = if area <= 760. && secondary {
            sort
        } else {
            Field::Weighted
        };
        fields.extend([(Field::Count, 88.), (main, 102.)]);
    }
    fields
}

impl Client {
    fn library_filters(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let f = &self.current.filters;
        let all = l.t("全部", "All");
        let years = std::iter::once(Choice::new(all, f.year.is_none(), None))
            .chain(
                self.catalog
                    .years
                    .iter()
                    .map(|&y| Choice::new(y.to_string(), f.year == Some(y), Some(y))),
            )
            .collect();
        row()
            .flex_shrink_0()
            .w_full()
            .flex_wrap()
            .gap(px(9.))
            .child(
                Picker::new(
                    "year",
                    l.t("发行年", "Year"),
                    years,
                    cx.listener(|this, y: &Option<u16>, w, cx| {
                        this.current.filters.year = *y;
                        this.refresh(cx);
                        w.focus(&this.focus, cx);
                    }),
                )
                .probe("year")
                .top_inset(60.),
            )
            .child(
                Picker::new(
                    "genre",
                    l.t("类型", "Genre"),
                    strip(all, &self.catalog.genres, f.genre.as_deref(), |name| {
                        l.genre(name)
                    }),
                    cx.listener(|this, s: &Option<String>, w, cx| {
                        this.current.filters.genre = s.clone();
                        this.refresh(cx);
                        w.focus(&this.focus, cx);
                    }),
                )
                .probe("genre")
                .top_inset(60.),
            )
            .child(
                Picker::new(
                    "platform",
                    l.t("平台", "Platform"),
                    strip(
                        all,
                        &self.catalog.platforms,
                        f.platform.as_deref(),
                        |name| name,
                    ),
                    cx.listener(|this, s: &Option<String>, w, cx| {
                        this.current.filters.platform = s.clone();
                        this.refresh(cx);
                        w.focus(&this.focus, cx);
                    }),
                )
                .probe("platform")
                .top_inset(60.),
            )
            .child(Switch::new(
                "ranked",
                l.t("至少 75 条评论", "75+ reviews"),
                f.ranked_only,
                cx.listener(|this, _, w, cx| {
                    this.current.filters.ranked_only = !this.current.filters.ranked_only;
                    this.refresh(cx);
                    w.focus(&this.focus, cx);
                }),
            ))
            .child(probe(
                "reset",
                glyph_btn(
                    "reset",
                    Icon::RotateCcw,
                    l.t("清除筛选与排序", "Reset filters and sort"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, w, cx| this.reset(w, cx))),
            ))
    }

    fn table_header(&self, p: Palette, cx: &Context<Self>) -> Div {
        let press = self.current.route == Route::Press;
        let sort = self.current.filters.sort;
        row()
            .w_full()
            .flex_shrink_0()
            .h(px(41.))
            .px(px(16.))
            .gap(px(3.))
            .children(
                columns(
                    self.area(),
                    press,
                    &self.catalog,
                    self.current.filters.sort.field,
                )
                .into_iter()
                .map(|(field, width)| {
                    let label = field_title(field, self.lang());
                    let selected = field == sort.field;
                    let color = if selected { p.blue } else { p.muted };
                    tap(("sort", field as usize))
                        .aria_label(label)
                        .relative()
                        .h(px(31.))
                        .rounded(px(7.))
                        .when_else(
                            width == 0.,
                            |d| d.flex_1(),
                            |d| d.w(px(width)).flex_shrink_0().justify_end(),
                        )
                        .with_feedback(p.row_feedback().confined())
                        .child(bold(label, 12.5, color).whitespace_nowrap())
                        .gap(px(4.))
                        .child(icon(
                            if selected {
                                if sort.ascending {
                                    Icon::ArrowUp
                                } else {
                                    Icon::ArrowDown
                                }
                            } else {
                                Icon::ArrowUpDown
                            },
                            12.,
                            if selected { color } else { p.faint },
                        ))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.current.filters.sort.toggle(field);
                            this.refresh(cx);
                            w.focus(&this.focus, cx);
                        }))
                }),
            )
            .child(div().w(px(if press { 29. } else { 85. })).flex_shrink_0())
    }

    fn table_row(&self, pos: usize, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        let Some(&i) = self.current.rows.get(pos) else {
            return div();
        };
        let press = self.current.route == Route::Press;
        let (id, title, sub, route) = if press {
            let s = &self.catalog.sources[i];
            (
                s.source_id.clone(),
                s.name.clone(),
                String::new(),
                Route::Source(i),
            )
        } else {
            let g = &self.catalog.games[i];
            let alias = self.catalog.chinese_names[i].filter(|_| self.lang() == Lang::Zh);
            let sub = alias
                .into_iter()
                .chain(g.developer.as_deref())
                .chain(g.genres.iter().take(2).map(|name| self.lang().genre(name)))
                .chain(g.platforms.iter().take(2).map(String::as_str))
                .take(4)
                .collect::<Vec<_>>()
                .join("   ·   ");
            (g.game_id.clone(), g.title.clone(), sub, Route::Game(i))
        };
        let active =
            self.current.cursor == pos && self.focus.is_focused(w) && w.last_input_was_keyboard();
        let line = row()
            .id((ElementId::from("record"), id.clone()))
            .w_full()
            .h(px(54.))
            .role(Role::ListBoxOption)
            .aria_label(title.clone())
            .aria_selected(active)
            .relative()
            .gap(px(3.))
            .cursor_pointer()
            .px(px(10.))
            .rounded(px(10.))
            .when(active, |d| d.bg(rgb(p.selected)).shadow(focus_ring(p.blue)))
            .with_feedback(p.row_feedback().confined())
            .children(
                columns(
                    self.area(),
                    press,
                    &self.catalog,
                    self.current.filters.sort.field,
                )
                .into_iter()
                .map(|(field, width)| {
                    if field == Field::Title {
                        let name = title.clone();
                        return col()
                            .flex_1()
                            .gap(px(1.))
                            .child(bold(name, 14., p.ink).truncate())
                            .when(!sub.is_empty(), |d| {
                                d.child(text(sub.clone(), 12., p.muted).truncate())
                            });
                    }
                    if press && field == Field::Count && width > 150. {
                        let n = self.catalog.sources[i].review_count;
                        let fraction = n as f32 / self.catalog.max_source_count.max(1) as f32;
                        return row()
                            .w(px(width))
                            .flex_shrink_0()
                            .justify_end()
                            .gap(px(12.))
                            .child(
                                div()
                                    .w(px(94.))
                                    .h(px(5.))
                                    .rounded_full()
                                    .bg(tint(p.blue, 24))
                                    .child(
                                        div()
                                            .w(relative(fraction))
                                            .h_full()
                                            .rounded_full()
                                            .bg(rgb(p.blue)),
                                    ),
                            )
                            .child(number(grouped(n), 14., p.ink).w(px(58.)).text_right());
                    }
                    let mut fg = p.muted;
                    let cell = if press {
                        let s = &self.catalog.sources[i];
                        match field {
                            Field::Language => s
                                .language
                                .as_deref()
                                .map(|v| self.lang().review_language(v))
                                .unwrap_or("—")
                                .to_owned(),
                            Field::Kind => s.source_type.as_deref().unwrap_or("—").to_owned(),
                            Field::Region => s.country_region.as_deref().unwrap_or("—").to_owned(),
                            Field::Count => grouped(s.review_count),
                            Field::Mean => {
                                fg = p.ink;
                                score(s.mean_score)
                            }
                            _ => {
                                fg = p.blue;
                                weight(s.base_weight)
                            }
                        }
                    } else {
                        let g = &self.catalog.games[i];
                        match field {
                            Field::Year => year(g),
                            Field::Count => grouped(g.review_count),
                            Field::Robust => score(g.ims_robust),
                            Field::Calibrated => score(g.ims_calibrated),
                            Field::Raw => score(g.ims_raw),
                            _ => {
                                fg = score_color(g.ims_weighted, p);
                                score(g.ims_weighted)
                            }
                        }
                    };
                    let highlight = field == Field::Weighted
                        || (field == self.current.filters.sort.field
                            && matches!(field, Field::Raw | Field::Robust | Field::Calibrated));
                    if highlight && field != Field::Weighted {
                        fg = p.blue;
                    }
                    row().w(px(width)).flex_shrink_0().justify_end().child(
                        row()
                            .justify_center()
                            .when(highlight, |d| {
                                d.bg(tint(fg, 25)).w(px(58.)).h(px(29.)).rounded(px(9.))
                            })
                            .child(number(cell, if highlight { 16. } else { 14. }, fg).truncate()),
                    )
                }),
            )
            .when_else(
                press,
                |d| {
                    d.child(row().w(px(29.)).justify_end().child(icon(
                        Icon::ChevronRight,
                        15.,
                        p.faint,
                    )))
                },
                |d| {
                    d.child(
                        row()
                            .w(px(85.))
                            .flex_shrink_0()
                            .justify_end()
                            .gap(px(4.))
                            .child(self.collection_button(i, true, true, p, cx))
                            .child(self.collection_button(i, false, true, p, cx)),
                    )
                },
            )
            .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| {
                this.current.cursor = pos;
                this.go(route, w, cx);
            }));
        let d = div()
            .w_full()
            .h(px(55.))
            .px(px(6.))
            .border_b_1()
            .border_color(rgb(p.divider));
        #[cfg(feature = "capture")]
        let d = d.on_children_prepainted(move |bounds, _, cx| {
            gpui_liquid_glass::capture::record(&format!("record/{id}"), &bounds, cx)
        });
        d.child(line)
    }

    pub(super) fn browse(&self, p: Palette, _w: &Window, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let press = self.current.route == Route::Press;
        let title = self.current.route.title(l);
        let count = self.current.rows.len();
        let sort = self.current.filters.sort;
        let selectors = [
            Field::Weighted,
            Field::Raw,
            Field::Robust,
            Field::Calibrated,
            Field::Title,
            Field::Year,
            Field::Count,
        ];
        let header = row()
            .w_full()
            .flex_shrink_0()
            .gap(px(13.))
            .child(big(title, 26., p.ink))
            .child(badge(grouped(count), p.blue))
            .child(gap())
            .when(!press, |d| {
                d.child(
                    Picker::new(
                        "sort-by",
                        l.t("排序", "Sort"),
                        selectors
                            .into_iter()
                            .map(|f| Choice::new(field_title(f, l), sort.field == f, f))
                            .collect(),
                        cx.listener(|this, f: &Field, w, cx| {
                            this.current.filters.sort.toggle(*f);
                            this.refresh(cx);
                            w.focus(&this.focus, cx);
                        }),
                    )
                    .probe("sort-by")
                    .top_inset(60.),
                )
                .child(
                    glyph_btn(
                        "reverse",
                        if sort.ascending {
                            Icon::ArrowUp
                        } else {
                            Icon::ArrowDown
                        },
                        l.t("反转排序", "Reverse order"),
                        false,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        let s = &mut this.current.filters.sort;
                        s.ascending = !s.ascending;
                        this.refresh(cx);
                    })),
                )
            });
        let list = uniform_list(
            "records",
            count,
            cx.processor(move |this, range: std::ops::Range<usize>, w, cx| {
                range.map(|i| this.table_row(i, p, w, cx)).collect()
            }),
        )
        .size_full()
        .track_scroll(&self.current.list);
        let table = col()
            .flex_1()
            .id("table")
            .role(Role::ListBox)
            .aria_label(title)
            .rounded(px(16.))
            .bg(rgb(p.sheet))
            .border_1()
            .border_color(rgb(p.divider))
            .child(self.table_header(p, cx))
            .child(hairline(p))
            .when_else(
                count == 0,
                |d| d.child(self.no_results(p, cx)),
                |d| {
                    d.child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .relative()
                            .overflow_hidden()
                            .mb(px(8.))
                            .child(list)
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .child(Scrollbar::vertical(&self.current.list)),
                            ),
                    )
                },
            );
        let press_note = l.t(
            "权重为媒体在所有类型与平台中的平均上下文权重。点击媒体查看历史表现。",
            "Weight is the mean across genre and platform contexts. Open a publication for its history.",
        );
        let rank_note = l.t(
            "按分数排序时，满 75 条评论的游戏优先。",
            "Score sorts put games with 75+ reviews first.",
        );
        col()
            .flex_1()
            .gap(px(12.))
            .pt(px(4.))
            .child(header)
            .when_else(
                press,
                |d| d.child(paragraph(press_note, p)),
                |d| d.child(self.library_filters(p, cx)),
            )
            .child(table)
            .child(
                row()
                    .gap(px(8.))
                    .flex_shrink_0()
                    .child(text(
                        l.t(
                            "↑ ↓  选择     Enter  打开     Ctrl F  搜索",
                            "↑ ↓  Select     Enter  Open     Ctrl F  Search",
                        ),
                        12.,
                        p.faint,
                    ))
                    .child(gap())
                    .when(!press && self.area() > 720., |d| {
                        d.child(text(rank_note, 12., p.faint))
                    }),
            )
    }
}
