use super::*;

pub(super) struct Artwork {
    pub logo: Arc<Image>,
    pub orbit: Option<Arc<RenderImage>>,
    pub peaks: Option<Arc<RenderImage>>,
}

impl Artwork {
    pub fn new(cx: &mut Context<Client>) -> Self {
        let renderer = cx.svg_renderer();
        let worker = cx.background_executor().spawn(async move {
            let png = |bytes: &[u8]| {
                Image::from_bytes(ImageFormat::Png, bytes.to_vec())
                    .to_image_data(renderer.clone())
                    .ok()
            };
            (
                png(include_bytes!(concat!(env!("OUT_DIR"), "/orbit.png"))),
                png(include_bytes!(concat!(env!("OUT_DIR"), "/peaks.png"))),
            )
        });
        cx.spawn(async move |view, cx| {
            let (orbit, peaks) = worker.await;
            let _ = view.update(cx, |this, cx| {
                this.art.orbit = orbit;
                this.art.peaks = peaks;
                cx.notify();
            });
        })
        .detach();
        Self {
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!(concat!(env!("OUT_DIR"), "/ims.png")).to_vec(),
            )),
            orbit: None,
            peaks: None,
        }
    }
}

/// Quiet reading surfaces. Navigation, popovers and the active tab use the
/// system-aware glass material supplied by the host.
pub(super) fn colors(cx: &App) -> Palette {
    let mut p = Palette::get(cx);
    if p.dark {
        p.canvas = 0x0c141f;
        p.soft = 0x1c2a39;
        p.sheet = 0x14202e;
        p.ink = 0xf2f8fe;
        p.blue = 0x63e6c7;
        p.muted = 0xa3b6c9;
        p.faint = 0x91a5ba;
        p.divider = 0x243444;
        p.border = 0x304255;
        p.selected = 0x173d40;
        p.plus = 0x63e6c7;
        p.amber = 0xffca83;
        p.minus = 0xff8e99;
        p.hover = 0x223143;
        p.card = [p.blue, 0x8dbbff, p.amber, 0xd2acff];
    } else {
        p.canvas = 0xf0f5f7;
        p.soft = 0xecf3f6;
        p.sheet = 0xffffff;
        p.ink = 0x152938;
        p.blue = 0x007965;
        p.muted = 0x51677b;
        p.faint = 0x5e7285;
        p.divider = 0xe5edf0;
        p.border = 0xd5e2e8;
        p.selected = 0xd6f2ec;
        p.plus = 0x007965;
        p.amber = 0x985609;
        p.minus = 0xb93f4a;
        p.hover = 0xe8f1f4;
        p.card = [p.blue, 0x2868ae, p.amber, 0x7856ab];
    }
    p
}

pub(super) fn grouped(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i != 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
pub(super) fn score(n: Option<f64>) -> String {
    n.map_or_else(|| "—".into(), |v| format!("{v:.1}"))
}
pub(super) fn weight(n: Option<f64>) -> String {
    n.map_or_else(|| "—".into(), |v| format!("{v:.3}"))
}
pub(super) fn date(d: Option<&str>) -> String {
    d.filter(|s| !s.is_empty())
        .unwrap_or("—")
        .chars()
        .take(10)
        .collect()
}
pub(super) fn year(g: &Game) -> String {
    g.release_year.map_or_else(|| "—".into(), |v| v.to_string())
}

pub(super) fn score_color(n: Option<f64>, p: Palette) -> u32 {
    match n {
        Some(x) if x >= 85. => p.plus,
        Some(x) if x >= 70. => p.card[1],
        Some(x) if x >= 55. => p.amber,
        Some(_) => p.minus,
        None => p.faint,
    }
}

pub(super) fn big(value: impl Into<SharedString>, size: f32, fg: u32) -> Div {
    bold(value, size, fg)
        .font_weight(FontWeight::BOLD)
        .line_height(px(size * 1.28))
}

pub(super) fn number(value: impl Into<SharedString>, size: f32, fg: u32) -> Div {
    bold(value, size, fg)
        .font_family("Bahnschrift")
        .line_height(px(size * 1.25))
        .whitespace_nowrap()
}

pub(super) fn paragraph(value: impl Into<SharedString>, p: Palette) -> Div {
    text(value, 14., p.muted)
        .whitespace_normal()
        .line_height(px(23.))
        .flex_shrink_0()
}

pub(super) fn surface(p: Palette) -> Div {
    col()
        .flex_shrink_0()
        .bg(rgb(p.sheet))
        .border_1()
        .border_color(rgb(p.divider))
        .rounded(px(17.))
        .p(px(19.))
        .gap(px(13.))
}

pub(super) fn section(label: impl Into<SharedString>, p: Palette) -> Div {
    bold(label, 17., p.ink).line_height(px(24.)).truncate()
}

pub(super) fn badge(label: impl Into<SharedString>, fg: u32) -> Div {
    row()
        .h(px(23.))
        .flex_shrink_0()
        .px(px(8.))
        .rounded(px(7.))
        .bg(tint(fg, 26))
        .child(bold(label, 12., fg).whitespace_nowrap())
}

pub(super) fn chip(
    id: impl Into<ElementId>,
    glyph: Icon,
    label: &'static str,
    active: bool,
    p: Palette,
) -> Stateful<Div> {
    let fg = if active { p.blue } else { p.ink };
    tap(id)
        .aria_label(label)
        .relative()
        .flex_shrink_0()
        .gap(px(7.))
        .h(px(34.))
        .px(px(12.))
        .rounded(px(17.))
        .bg(if active {
            tint(p.blue, 29)
        } else {
            rgb(p.soft)
        })
        .with_feedback(p.feedback().confined())
        .child(icon(glyph, 15., fg))
        .child(bold(label, 13., fg).whitespace_nowrap())
}

pub(super) fn glyph_btn(
    id: impl Into<ElementId>,
    glyph: Icon,
    label: &'static str,
    active: bool,
    p: Palette,
) -> Stateful<Div> {
    tap(id)
        .relative()
        .flex_shrink_0()
        .aria_label(label)
        .size(px(33.))
        .justify_center()
        .rounded_full()
        .when(active, |d| d.bg(tint(p.blue, 30)))
        .with_feedback(p.feedback().confined())
        .child(icon(glyph, 17., if active { p.blue } else { p.muted }))
        .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
}

pub(super) fn link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<Div> {
    let label = label.into();
    tap(id)
        .aria_label(label.clone())
        .relative()
        .h(px(30.))
        .px(px(6.))
        .gap(px(4.))
        .rounded(px(9.))
        .with_feedback(p.row_feedback().confined())
        .child(bold(label, 13., p.blue).truncate())
        .child(icon(Icon::ArrowUpRight, 14., p.blue))
}

pub(super) fn external(
    id: impl Into<ElementId>,
    label: &'static str,
    url: &str,
    p: Palette,
) -> Option<Stateful<Div>> {
    let url = web_url(url)?;
    let target = url.clone();
    Some(
        link(id, label, p)
            .tooltip(move |w, cx| Tooltip::new(target.clone()).build(w, cx))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                cx.open_url(&url);
            }),
    )
}

/// Capture probes wrap controls only in the replay build. Normal builds keep
/// the same intrinsic dimensions and have no dependency on the capture host.
pub(super) fn probe(_name: impl AsRef<str> + 'static, value: impl IntoElement) -> Div {
    let d = div().flex_shrink_0().child(value);
    #[cfg(feature = "capture")]
    let d = d.on_children_prepainted(move |bounds, _, cx| {
        gpui_liquid_glass::capture::record(_name.as_ref(), &bounds, cx)
    });
    d
}

pub(super) fn strip(
    label: &str,
    items: &[String],
    selected: Option<&str>,
    display: impl Fn(&str) -> &str,
) -> Vec<Choice<Option<String>>> {
    std::iter::once(Choice::new(label, selected.is_none(), None))
        .chain(items.iter().map(|s| {
            Choice::new(
                display(s).to_owned(),
                Some(s.as_str()) == selected,
                Some(s.clone()),
            )
        }))
        .collect()
}

impl Client {
    pub(super) fn compact(&self) -> bool {
        self.width < 1010. || self.prefs.collapsed
    }
    pub(super) fn side(&self) -> f32 {
        if self.compact() { 60. } else { 186. }
    }
    pub(super) fn gutter(&self) -> f32 {
        if self.width < 1010. { 13. } else { 21. }
    }
    pub(super) fn area(&self) -> f32 {
        self.width - self.side() - self.gutter() * 3.
    }
    pub(super) fn narrow(&self) -> bool {
        self.area() < 835.
    }
    pub(super) fn document(&self, content: Div, cx: &Context<Self>) -> Div {
        self.current.article.wrap(
            "article",
            content.w_full().pb(px(14.)).pr(px(7.)),
            cx,
            |v| &mut v.current.article,
        )
    }
    pub(super) fn collection_button(
        &self,
        i: usize,
        compare: bool,
        small: bool,
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let id = self.catalog.games[i].game_id.clone();
        let l = self.lang();
        let (prefix, glyph, label, active) = if compare {
            let on = self.prefs.compare.contains(&id);
            (
                "compare",
                if on { Icon::Check } else { Icon::Columns2 },
                if on {
                    l.t("移出对比", "Remove")
                } else {
                    l.t("加入对比", "Compare")
                },
                on,
            )
        } else {
            let on = self.prefs.saved.contains(&id);
            (
                "save",
                if on {
                    Icon::BookmarkCheck
                } else {
                    Icon::Bookmark
                },
                if on {
                    l.t("已收藏", "Saved")
                } else {
                    l.t("收藏", "Save")
                },
                on,
            )
        };
        let key = (ElementId::from(prefix), id.clone());
        let button = if small {
            glyph_btn(key, glyph, label, active, p)
        } else {
            chip(key, glyph, label, active, p)
        };
        probe(
            format!("{prefix}/{id}"),
            button.on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.mark(i, compare, cx);
            })),
        )
    }

    pub(super) fn game_link(
        &self,
        id: impl Into<ElementId>,
        i: usize,
        p: Palette,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let name = self.catalog.games[i].title.clone();
        tap(id)
            .aria_label(name.clone())
            .min_w_0()
            .relative()
            .rounded(px(7.))
            .child(bold(name.clone(), 14., p.ink).truncate())
            .tooltip(move |w, cx| Tooltip::new(name.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| this.go(Route::Game(i), w, cx)))
    }
}
