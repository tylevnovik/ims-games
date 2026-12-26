use super::*;
use gpui_liquid_glass::{
    ActivityIndicator, WindowShell,
    components::caption_controls,
    empty_state,
    gpui::component::TitleBar,
    surfaces::{search_field, sidebar},
};

impl Client {
    fn header(&self, p: Palette, w: &Window, cx: &Context<Self>) -> impl IntoElement {
        let l = self.lang();
        let can_collapse = self.width >= 1010.;
        let brand = row()
            .w(px(if self.width < 920. {
                150.
            } else {
                self.gutter() + 186.
            }))
            .flex_shrink_0()
            .gap(px(9.))
            .child(img(self.art.logo.clone()).size(px(33.)))
            .child(big(TITLE, 18., p.ink).whitespace_nowrap())
            .when(can_collapse, |d| {
                d.child(gap()).child(
                    glyph_btn(
                        "collapse",
                        if self.prefs.collapsed {
                            Icon::PanelLeftOpen
                        } else {
                            Icon::PanelLeftClose
                        },
                        l.t("切换侧栏", "Toggle sidebar"),
                        false,
                        p,
                    )
                    .occlude()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.prefs.collapsed = !this.prefs.collapsed;
                        this.persist(cx);
                    })),
                )
            });
        let history = |back: bool| {
            let disabled = if back {
                self.back.is_empty()
            } else {
                self.forward.is_empty()
            };
            let (id, glyph, label) = if back {
                (
                    "back",
                    Icon::ChevronLeft,
                    l.t("后退  Alt+←", "Back  Alt+Left"),
                )
            } else {
                (
                    "forward",
                    Icon::ChevronRight,
                    l.t("前进  Alt+→", "Forward  Alt+Right"),
                )
            };
            probe(
                id,
                glyph_btn(id, glyph, label, false, p)
                    .occlude()
                    .when(disabled, |d| d.opacity(0.37).cursor_default())
                    .on_click(cx.listener(move |this, _, w, cx| this.travel(back, w, cx))),
            )
        };
        let is_table = self.current.route.has_table();
        let search_box = row()
            .flex_1()
            .max_w(px(if self.width > 1000. { 365. } else { 255. }))
            .rounded(px(18.))
            .occlude()
            .bg(rgb(p.sheet))
            .border_1()
            .border_color(rgb(p.border))
            .when_else(
                is_table,
                |d| d.child(search_field(p, &self.query).bg(rgba(0)).w_full()),
                |d| {
                    let label = l.t("搜索游戏", "Find a game");
                    d.child(
                        tap("global-search")
                            .aria_label(label)
                            .w_full()
                            .h(px(34.))
                            .gap(px(8.))
                            .rounded_full()
                            .px(px(12.))
                            .child(icon(Icon::Search, 16., p.muted))
                            .child(text(label, 13.5, p.muted).truncate())
                            .child(gap())
                            .when(self.width > 840., |d| {
                                d.child(text("Ctrl K", 12., p.faint).flex_shrink_0())
                            })
                            .on_click(cx.listener(|this, _, w, cx| this.search(true, w, cx))),
                    )
                },
            );
        let bar = row()
            .size_full()
            .pl(px(self.gutter()))
            .gap(px(5.))
            .child(brand)
            .child(history(true))
            .child(history(false))
            .when(self.width >= 930., |d| {
                d.child(
                    bold(self.current.route.title(l), 15., p.ink)
                        .ml(px(5.))
                        .flex_shrink_0(),
                )
            })
            .child(gap())
            .when(self.reader.is_some(), |d| d.child(search_box))
            .child(div().w(px(7.)))
            .child(probe(
                "language",
                tap("language")
                    .relative()
                    .aria_label(l.t("切换到英文", "中文界面"))
                    .occlude()
                    .h(px(33.))
                    .rounded_full()
                    .px(px(8.))
                    .gap(px(6.))
                    .with_feedback(p.feedback())
                    .child(icon(Icon::Languages, 16., p.muted))
                    .when(self.width > 880., |d| {
                        d.child(bold(l.t("EN", "中"), 12., p.muted))
                    })
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.prefs.lang.switch();
                        this.language(w, cx);
                        this.persist(cx);
                    })),
            ))
            .child(probe(
                "theme",
                glyph_btn(
                    "theme",
                    if p.dark { Icon::Sun } else { Icon::Moon },
                    l.t("切换明暗主题", "Toggle light and dark"),
                    false,
                    p,
                )
                .occlude()
                .on_click(cx.listener(|this, _, w, cx| {
                    appearance::flip(w, cx);
                    this.prefs.mode = appearance::current(cx).mode;
                    this.persist(cx);
                })),
            ))
            .child(div().w(px(8.)))
            .child(caption_controls(w.is_maximized(), p, Labels::get(cx)));
        TitleBar::new()
            .window_controls(false)
            .h(px(61.))
            .pl_0()
            .pr_0()
            .bg(rgba(0))
            .border_color(rgba(0))
            .child(bar)
    }

    fn navigation(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let compact = self.compact();
        let short = self.height < 665.;
        let active = match self.current.route {
            Route::Source(_) => Route::Press,
            Route::Game(_) => self
                .back
                .iter()
                .rev()
                .map(|f| f.route)
                .find(|r| NAV.contains(r))
                .unwrap_or(Route::Library),
            r => r,
        };
        let mut tabs = Tabs::new(
            "navigation",
            col().gap(px(if short { 2. } else { 5. })).w_full(),
        )
        .vertical();
        for (i, route) in NAV.into_iter().enumerate() {
            if i == 0 || i == 5 || i == 7 {
                let header = match i {
                    0 => l.t("浏览", "BROWSE"),
                    5 => l.t("个人", "PERSONAL"),
                    _ => l.t("关于", "ABOUT"),
                };
                let spacer = if compact || short {
                    div().h(px(if i == 0 { 2. } else { 10. })).flex_shrink_0()
                } else {
                    bold(header, 11.5, p.faint)
                        .pl(px(13.))
                        .h(px(24.))
                        .mt(px(if i == 0 { 6. } else { 17. }))
                        .flex_shrink_0()
                };
                tabs.heading(spacer);
            }
            let selected = active == route;
            let count = match route {
                Route::Saved => self.prefs.saved.len(),
                Route::Compare => self.prefs.compare.len(),
                _ => 0,
            };
            let label = route.title(l);
            let entry = WindowShell::entry(
                ("route", i),
                p,
                route.icon(),
                label,
                selected,
                if compact { 0. } else { 1. },
            )
            .h(px(if short { 36. } else { 41. }))
            .rounded(px(18.))
            .when(!compact, |d| d.pr(px(11.)))
            .when(count > 0 && !compact, |d| {
                d.child(gap())
                    .child(number(count.to_string(), 13., p.muted))
            });
            tabs.item(
                selected,
                entry,
                cx.listener(move |this, _, w, cx| this.go(route, w, cx)),
            );
        }
        let online = self.location == Location::Online;
        let status = if online {
            l.t("网站数据", "Online")
        } else {
            l.t("离线数据", "Offline")
        };
        let info = &self.catalog.meta;
        sidebar(p)
            .w(px(self.side()))
            .p(px(if compact { 9. } else { 11. }))
            .gap(px(6.))
            .rounded(px(22.))
            .child(tabs)
            .child(gap())
            .when(!compact && !short, |d| {
                d.child(
                    col()
                        .px(px(12.))
                        .pb(px(9.))
                        .gap(px(6.))
                        .child(
                            row()
                                .gap(px(8.))
                                .child(dot(p.plus))
                                .child(bold(status, 13., p.ink)),
                        )
                        .child(
                            text(
                                format!(
                                    "{}   ·   v{}",
                                    date(Some(&info.build_timestamp)),
                                    info.algorithm_version
                                ),
                                12.,
                                p.muted,
                            )
                            .truncate(),
                        ),
                )
            })
    }

    fn status(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let retry = |this: &mut Self, _: &ClickEvent, w: &mut Window, cx: &mut Context<Self>| {
            w.focus(&this.focus, cx);
            if this.reader.is_none() {
                this.open(this.location.clone(), cx);
            } else {
                this.detail(cx);
            }
        };
        let area = col()
            .flex_1()
            .justify_center()
            .items_center()
            .gap(px(15.))
            .px(px(30.));
        if let Some(message) = &self.current.error {
            area.child(icon(Icon::CloudOff, 35., p.muted))
                .child(section(
                    l.t("暂时无法读取数据", "Couldn't load this data"),
                    p,
                ))
                .child(paragraph(message.clone(), p).max_w(px(610.)))
                .child(
                    row()
                        .gap(px(12.))
                        .justify_center()
                        .flex_wrap()
                        .child(probe(
                            "retry",
                            chip("retry", Icon::RefreshCw, l.t("重试", "Retry"), true, p)
                                .on_click(cx.listener(retry)),
                        ))
                        .when(self.reader.is_none(), |d| {
                            d.child(
                                chip(
                                    "recover-zip",
                                    Icon::FileArchive,
                                    l.t("打开数据包", "Open ZIP"),
                                    false,
                                    p,
                                )
                                .on_click(
                                    cx.listener(|this, _, w, cx| this.choose_data(false, w, cx)),
                                ),
                            )
                            .child(
                                chip(
                                    "recover-dir",
                                    Icon::Files,
                                    l.t("选择数据目录", "Open folder"),
                                    false,
                                    p,
                                )
                                .on_click(
                                    cx.listener(|this, _, w, cx| this.choose_data(true, w, cx)),
                                ),
                            )
                        })
                        .when(
                            self.reader.is_none() && self.location != Location::Online,
                            |d| {
                                d.child(
                                    chip(
                                        "online-recovery",
                                        Icon::Globe,
                                        l.t("从网站加载", "Use website data"),
                                        false,
                                        p,
                                    )
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.open(Location::Online, cx)
                                        }),
                                    ),
                                )
                            },
                        )
                        .when(!self.back.is_empty(), |d| {
                            d.child(
                                chip("return", Icon::ArrowLeft, l.t("返回", "Back"), false, p)
                                    .on_click(
                                        cx.listener(|this, _, w, cx| this.travel(true, w, cx)),
                                    ),
                            )
                        }),
                )
        } else {
            area.child(ActivityIndicator::new()).child(text(
                if self.opening.as_ref().unwrap_or(&self.location) == &Location::Online {
                    l.t("正在读取网站数据…", "Loading website data…")
                } else {
                    l.t("正在读取评分…", "Loading scores…")
                },
                15.,
                p.muted,
            ))
        }
    }

    fn content(&self, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        if self.loading.is_some() || self.current.error.is_some() || self.reader.is_none() {
            return self.status(p, cx);
        }
        match self.current.route {
            Route::Home => self.discover(p, cx),
            Route::Library | Route::Saved | Route::Press => self.browse(p, w, cx),
            Route::Greatest => self.greatest(p, cx),
            Route::Awards => self.awards(p, cx),
            Route::Game(i) => self.game(i, p, cx),
            Route::Source(i) => self.publication(i, p, cx),
            Route::Compare => self.compare(p, cx),
            Route::Guide => self.guide(p, cx),
        }
    }

    pub(super) fn no_results(&self, p: Palette, cx: &Context<Self>) -> Div {
        let l = self.lang();
        let saved = self.current.route == Route::Saved && self.prefs.saved.is_empty();
        let (label, hint, action) = if saved {
            (
                l.t("还没有收藏游戏", "No saved games"),
                l.t(
                    "在游戏行或详情页点击书签，随时回来查看。",
                    "Bookmark games from the list or detail view.",
                ),
                l.t("浏览游戏库", "Browse library"),
            )
        } else {
            (
                l.t("没有符合条件的结果", "No matches"),
                l.t(
                    "换个关键词，或清除筛选后再试。",
                    "Try another search or clear the filters.",
                ),
                l.t("清除筛选", "Clear filters"),
            )
        };
        col().flex_1().items_center().justify_center().child(
            empty_state(
                if saved { Icon::Bookmark } else { Icon::SearchX },
                label,
                hint,
                p,
            )
            .child(probe(
                "reset-empty",
                chip("clear-empty", Icon::ArrowRight, action, true, p).on_click(cx.listener(
                    move |this, _, w, cx| {
                        if saved {
                            this.go(Route::Library, w, cx)
                        } else {
                            this.reset(w, cx)
                        }
                    },
                )),
            )),
        )
    }
}

impl Render for Client {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.width = w.viewport_size().width.into();
        self.height = w.viewport_size().height.into();
        self.current.article.tick(w, cx);
        let p = colors(cx);
        let g = self.gutter();
        let mut body = row()
            .items_stretch()
            .flex_1()
            .min_h_0()
            .px(px(g))
            .pb(px(g))
            .gap(px(g));
        if self.reader.is_some() {
            body = body.child(self.navigation(p, cx));
        }
        body = body.child(self.content(p, w, cx));
        col()
            .id("ims")
            .size_full()
            .relative()
            .bg(rgb(p.canvas))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .when(p.glass, |d| {
                d.child(div().absolute().inset_0().bg(linear_gradient(
                    135.,
                    linear_color_stop(tint(if p.dark { 0x188b81 } else { 0x6dcfc6 }, 46), 0.),
                    linear_color_stop(tint(p.canvas, 0), 0.36),
                )))
            })
            .child(self.header(p, w, cx))
            .child(body)
            .children(
                self.notice
                    .layer(Placement::Bottom, w, cx, |this| &mut this.notice),
            )
    }
}
