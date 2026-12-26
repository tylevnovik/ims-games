mod awards;
mod browse;
mod common;
mod discover;
mod frame;
mod game;
mod guide;
mod labels;
mod publications;
#[cfg(feature = "capture")]
pub mod replay;
mod reviews;
mod shell;

use crate::{
    catalog::{Catalog, Field, Filters, readable},
    profile::{Lang, Profile},
    records::{Game, GameDetail, Review, SourceDetail},
    review::{Counts, Lens, ReviewFilter},
    storage::{Location, Reader, WEBSITE, web_url},
};
use common::*;
use frame::{Frame, NAV, Route, Tab};
use gpui_liquid_glass::{
    Choice, ControlStyle, Mode, Motion, Notice, Palette, Pane, Picker, Placement, Surface, Tabs,
    WindowConfig, appearance,
    components::{Labels, bold, col, dot, gap, hairline, icon, row, tap, text, tint},
    gpui::{
        assets::IconName as Icon,
        component::{input::InputState, tooltip::Tooltip},
        prelude::*,
        *,
    },
};
use std::{path::PathBuf, sync::Arc};

const TITLE: &str = "IMS Games";
const WINDOW: WindowConfig = WindowConfig {
    initial_size: (1280., 830.),
    min_size: (760., 560.),
    custom_titlebar: true,
};

struct Client {
    catalog: Arc<Catalog>,
    reader: Option<Arc<Reader>>,
    location: Location,
    opening: Option<Location>,
    local: Option<Location>,
    prefs: Profile,
    profile: Option<PathBuf>,
    current: Frame,
    back: Vec<Frame>,
    forward: Vec<Frame>,
    loading: Option<Task<()>>,
    notice: Notice,
    focus: FocusHandle,
    query: Entity<InputState>,
    art: Artwork,
    width: f32,
    height: f32,
}

pub fn run(location: Location) {
    let path = Profile::path();
    let prefs = path.as_deref().map(Profile::read).transpose();
    let failed = prefs.is_err();
    let prefs = prefs.unwrap_or_default().unwrap_or_default();
    gpui_liquid_glass::run_with_config(TITLE, prefs.settings(), WINDOW, move |w, cx| {
        let mut view = Client::new(location, prefs, if failed { None } else { path }, w, cx);
        if failed {
            view.notice.error(view.lang().t(
                "设置文件损坏或无法读取。本次更改仅在当前会话生效。",
                "Cannot read settings. Changes will stay in this session.",
            ));
        }
        view
    });
}

impl Client {
    fn new(
        location: Location,
        prefs: Profile,
        profile: Option<PathBuf>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let query = cx.new(|cx| InputState::new(w, cx));
        cx.observe(&query, |this, input, cx| {
            let value = input.read(cx).value();
            if *this.current.query() != value.as_str() {
                *this.current.query() = value.to_string();
                if this.current.tab == Tab::Personal {
                    this.current.article.reset();
                    cx.notify();
                } else {
                    this.refresh(cx);
                }
            }
        })
        .detach();
        let focus = cx.focus_handle().tab_stop(true);
        w.focus(&focus, cx);
        let local = matches!(location, Location::Local(_)).then(|| location.clone());
        let mut this = Self {
            location,
            opening: None,
            local,
            prefs,
            profile,
            reader: None,
            catalog: Default::default(),
            current: Frame::new(Route::Home),
            back: Vec::new(),
            forward: Vec::new(),
            loading: None,
            notice: Notice::default(),
            focus,
            query,
            art: Artwork::new(cx),
            width: 0.,
            height: 0.,
        };
        this.language(w, cx);
        this.open(this.location.clone(), cx);
        this
    }
    fn lang(&self) -> Lang {
        self.prefs.lang
    }

    fn language(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        cx.set_global(if self.lang() == Lang::Zh {
            Labels::chinese()
        } else {
            Labels::default()
        });
        self.sync_query(w, cx);
    }

    fn sync_query(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        let label = match self.current.route {
            Route::Press => l.t("搜索媒体名称", "Search publications"),
            Route::Game(_) if self.current.tab == Tab::Personal => {
                l.t("查找媒体", "Find a publication")
            }
            Route::Game(_) => l.t("搜索媒体或评论人", "Find a reviewer or outlet"),
            Route::Saved => l.t("搜索收藏", "Search saved games"),
            _ => l.t("搜索游戏", "Find games"),
        };
        let value = self.current.query().clone();
        self.query.update(cx, |s, cx| {
            s.set_placeholder(label, w, cx);
            if s.value().as_str() != value {
                s.set_value(value, w, cx);
            }
        });
    }

    fn persist(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = &self.profile
            && let Err(e) = self.prefs.save(path)
        {
            self.notice.error(format!(
                "{} · {e}",
                self.lang()
                    .t("无法保存偏好设置", "Unable to save preferences")
            ));
        }
        cx.notify();
    }

    fn open(&mut self, location: Location, cx: &mut Context<Self>) {
        // Drop the previous receiving task to prevent a late generation taking over.
        let reader = location.clone();
        // When there is no usable catalog, Retry must use the last choice.
        // Otherwise keep the active location until the replacement succeeds.
        if self.reader.is_none() {
            self.location = location.clone();
        }
        self.opening = Some(location.clone());
        self.notice.clear();
        self.current.error = None;
        let request = cx.background_executor().spawn(async move { reader.open() });
        self.loading = Some(cx.spawn(async move |view, cx| {
            let response = request.await;
            let _ = view.update(cx, |this, cx| {
                this.loading = None;
                this.opening = None;
                match response {
                    Ok((catalog, reader)) => {
                        this.catalog = catalog;
                        this.reader = Some(reader);
                        if matches!(location, Location::Local(_)) {
                            this.local = Some(location.clone());
                        }
                        this.location = location;
                        this.current = Frame::new(Route::Home);
                        this.back.clear();
                        this.forward.clear();
                    }
                    Err(e) if this.reader.is_some() => {
                        this.notice.error(format!(
                            "{} · {e:#}",
                            this.lang()
                                .t("载入失败，保留原数据", "Load failed. Keeping previous data")
                        ));
                    }
                    Err(e) => this.current.error = Some(format!("{e:#}")),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn detail(&mut self, cx: &mut Context<Self>) {
        enum Response {
            Game(GameDetail, Counts),
            Source(SourceDetail),
        }
        let Some(reader) = self.reader.clone() else {
            return;
        };
        let route = self.current.route;
        let id = match route {
            Route::Game(i) if self.current.game.is_none() => self.catalog.games[i].game_id.clone(),
            Route::Source(i) if self.current.source.is_none() => {
                self.catalog.sources[i].source_id.clone()
            }
            _ => return,
        };
        self.current.error = None;
        let job = cx.background_executor().spawn(async move {
            if matches!(route, Route::Game(_)) {
                reader.game(&id).map(|g| {
                    let counts = Counts::new(&g);
                    Response::Game(g, counts)
                })
            } else {
                reader.source(&id).map(Response::Source)
            }
        });
        self.loading = Some(cx.spawn(async move |view, cx| {
            let result = job.await;
            let _ = view.update(cx, |this, cx| {
                if this.current.route != route {
                    return;
                }
                this.loading = None;
                match result {
                    Ok(Response::Game(g, counts)) => {
                        this.current.game = Some((g, counts));
                        this.refresh(cx);
                    }
                    Ok(Response::Source(s)) => this.current.source = Some(s),
                    Err(e) => this.current.error = Some(format!("{e:#}")),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.current.refresh(&self.catalog, &self.prefs, true);
        cx.notify();
    }
    fn reset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.current.filters = Frame::new(self.current.route).filters;
        self.current.reviews = Default::default();
        self.sync_query(w, cx);
        self.refresh(cx);
        w.focus(&self.focus, cx);
    }
    fn activate(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.loading = None;
        self.opening = None;
        self.notice.clear();
        self.sync_query(w, cx);
        w.focus(&self.focus, cx);
        if self.current.route.has_table() {
            self.current.refresh(&self.catalog, &self.prefs, false);
        }
        self.detail(cx);
        cx.notify();
    }

    fn go(&mut self, route: Route, w: &mut Window, cx: &mut Context<Self>) {
        if self.reader.is_none() || self.current.route == route {
            return;
        }
        self.forward.clear();
        let old = std::mem::replace(&mut self.current, Frame::new(route));
        self.back.push(old);
        if self.back.len() > 24 {
            self.back.remove(0);
        }
        self.activate(w, cx);
    }
    fn travel(&mut self, back: bool, w: &mut Window, cx: &mut Context<Self>) {
        let (from, to) = if back {
            (&mut self.back, &mut self.forward)
        } else {
            (&mut self.forward, &mut self.back)
        };
        if let Some(previous) = from.pop() {
            to.push(std::mem::replace(&mut self.current, previous));
            self.activate(w, cx);
        }
    }
    fn tab(&mut self, tab: Tab, w: &mut Window, cx: &mut Context<Self>) {
        self.current.tab = tab;
        self.current.article.reset();
        self.current.expanded = None;
        self.current.expanded_charts = [false; 2];
        self.sync_query(w, cx);
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn mark(&mut self, i: usize, compare: bool, cx: &mut Context<Self>) {
        let id = &self.catalog.games[i].game_id;
        let l = self.lang();
        if compare {
            match self.prefs.toggle_compare(id) {
                Some(true) => self.notice.done(format!(
                    "{} · {}/3",
                    l.t("已加入对比", "Added to comparison"),
                    self.prefs.compare.len()
                )),
                Some(false) => self
                    .notice
                    .done(l.t("已从对比中移除", "Removed from comparison")),
                None => self.notice.attention(l.t(
                    "最多对比三款游戏，请先移除一款。",
                    "Compare up to three games. Remove one first.",
                )),
            }
        } else {
            let added = self.prefs.toggle_saved(id);
            self.notice.done(if added {
                l.t("已收藏", "Saved")
            } else {
                l.t("已取消收藏", "Removed from saved games")
            });
            if self.current.route == Route::Saved {
                self.current.refresh(&self.catalog, &self.prefs, false);
            }
        }
        self.persist(cx);
    }

    fn search(&mut self, global: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !global && matches!(self.current.route, Route::Game(_)) {
            if self.current.tab == Tab::Overview {
                self.tab(Tab::Reviews, w, cx);
            }
        } else if global || !self.current.route.has_table() {
            self.go(Route::Library, w, cx);
        }
        w.focus(&self.query.focus_handle(cx), cx);
        cx.notify();
    }

    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = e.keystroke.key.as_str();
        let m = e.keystroke.modifiers;
        let typing = self.query.focus_handle(cx).is_focused(w);
        let route = self.current.route;
        if self.reader.is_none() {
            return;
        }
        match key {
            "f" | "k" if m.control => self.search(key == "k", w, cx),
            "left" if m.alt => self.travel(true, w, cx),
            "right" if m.alt => self.travel(false, w, cx),
            "escape" if typing => {
                self.query.update(cx, |s, cx| s.set_value("", w, cx));
                w.focus(&self.focus, cx);
            }
            "escape" if self.notice.dismissible() => {
                self.notice.clear();
                cx.notify();
            }
            "escape" if self.current.expanded.is_some() => {
                self.current.expanded = None;
                cx.notify();
            }
            "escape" => self.travel(true, w, cx),
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" if m.control => {
                self.go(NAV[(key.as_bytes()[0] - b'1') as usize], w, cx);
            }
            "d" if m.control && matches!(route, Route::Game(_)) => {
                if let Route::Game(i) = route {
                    self.mark(i, false, cx);
                }
            }
            "enter" if route.has_table() && (typing || self.focus.is_focused(w)) => {
                if let Some(r) = self.current.selected() {
                    self.go(r, w, cx);
                }
            }
            _ if m.control || m.alt || (!self.focus.is_focused(w) && !typing) => return,
            "down" | "up" | "home" | "end" | "pageup" | "pagedown"
                if route.has_table() && (!typing || matches!(key, "down" | "up")) =>
            {
                let n = self.current.cursor;
                let pos = match key {
                    "down" => n + 1,
                    "up" => n.saturating_sub(1),
                    "home" => 0,
                    "end" => usize::MAX,
                    "pageup" => n.saturating_sub(8),
                    _ => n + 8,
                };
                self.current.select(pos);
                w.focus(&self.focus, cx);
                cx.notify();
            }
            "home" | "end" | "pageup" | "pagedown" if !typing => {
                let pane = &mut self.current.article;
                pane.glide.cancel();
                let max = pane.scroll.max_offset().y;
                let amount = pane.scroll.bounds().size.height * 0.8;
                let mut p = pane.scroll.offset();
                p.y = match key {
                    "home" => px(0.),
                    "end" => -max,
                    "pageup" => (p.y + amount).min(px(0.)),
                    _ => (p.y - amount).max(-max),
                };
                pane.scroll.set_offset(p);
                cx.notify();
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
    }
}
