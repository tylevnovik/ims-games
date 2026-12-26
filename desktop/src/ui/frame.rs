use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Route {
    #[default]
    Home,
    Library,
    Greatest,
    Awards,
    Press,
    Saved,
    Compare,
    Guide,
    Game(usize),
    Source(usize),
}

pub(super) const NAV: [Route; 8] = [
    Route::Home,
    Route::Library,
    Route::Greatest,
    Route::Awards,
    Route::Press,
    Route::Saved,
    Route::Compare,
    Route::Guide,
];

impl Route {
    pub fn title(self, l: Lang) -> &'static str {
        match self {
            Self::Home => l.t("发现", "Discover"),
            Self::Library => l.t("游戏库", "Library"),
            Self::Greatest => l.t("历史榜单", "All-time top 50"),
            Self::Awards => l.t("年度游戏", "Awards"),
            Self::Press => l.t("评分媒体", "Publications"),
            Self::Saved => l.t("我的收藏", "Saved"),
            Self::Compare => l.t("游戏对比", "Compare"),
            Self::Guide => l.t("说明与设置", "Guide & settings"),
            Self::Game(_) => l.t("游戏详情", "Game details"),
            Self::Source(_) => l.t("媒体档案", "Publication"),
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Self::Home => Icon::Compass,
            Self::Library => Icon::Gamepad2,
            Self::Greatest => Icon::Trophy,
            Self::Awards => Icon::Medal,
            Self::Press => Icon::Newspaper,
            Self::Saved => Icon::Bookmark,
            Self::Compare => Icon::Columns2,
            Self::Guide => Icon::Settings2,
            Self::Game(_) => Icon::Gamepad2,
            Self::Source(_) => Icon::Newspaper,
        }
    }
    pub fn has_table(self) -> bool {
        matches!(self, Self::Library | Self::Saved | Self::Press)
    }
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Tab {
    #[default]
    Overview,
    Reviews,
    Personal,
}

pub(super) struct Frame {
    pub route: Route,
    pub tab: Tab,
    pub filters: Filters,
    pub reviews: ReviewFilter,
    pub lens: Lens,
    pub rows: Vec<usize>,
    pub cursor: usize,
    pub season: usize,
    pub slide: usize,
    pub expanded: Option<usize>,
    pub page: usize,
    pub outlet_query: String,
    pub expanded_charts: [bool; 2],
    pub article: Pane,
    pub list: UniformListScrollHandle,
    pub game: Option<(GameDetail, Counts)>,
    pub source: Option<SourceDetail>,
    pub error: Option<String>,
}

impl Frame {
    pub fn new(route: Route) -> Self {
        let mut filters = Filters::default();
        if route == Route::Press {
            filters.sort.field = Field::Count;
        }
        Self {
            route,
            tab: Tab::Overview,
            filters,
            reviews: Default::default(),
            lens: Default::default(),
            rows: vec![],
            cursor: 0,
            season: 0,
            slide: 0,
            expanded: None,
            page: 0,
            outlet_query: String::new(),
            expanded_charts: [false; 2],
            article: Pane::default(),
            list: UniformListScrollHandle::new(),
            game: None,
            source: None,
            error: None,
        }
    }

    pub fn query(&mut self) -> &mut String {
        if self.tab == Tab::Personal {
            &mut self.outlet_query
        } else if matches!(self.route, Route::Game(_)) {
            &mut self.reviews.query
        } else {
            &mut self.filters.query
        }
    }

    pub fn refresh(&mut self, c: &Catalog, p: &Profile, reset: bool) {
        let active = self.rows.get(self.cursor).copied();
        self.rows = match self.route {
            Route::Library => c.library(&self.filters, None),
            Route::Saved => c.library(&self.filters, Some(&p.saved)),
            Route::Press => c.publications(&self.filters.query, self.filters.sort),
            Route::Game(_) => self
                .game
                .as_ref()
                .map(|(g, _)| self.reviews.results(&g.reviews))
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        if reset {
            self.cursor = 0;
            self.list.scroll_to_item_strict(0, ScrollStrategy::Top);
            self.article.reset();
            self.expanded = None;
            self.page = 0;
        } else {
            self.cursor = active
                .and_then(|k| self.rows.iter().position(|&i| i == k))
                .unwrap_or_else(|| self.cursor.min(self.rows.len().saturating_sub(1)));
        }
    }

    pub fn select(&mut self, row: usize) {
        self.cursor = row.min(self.rows.len().saturating_sub(1));
        self.list
            .scroll_to_item(self.cursor, ScrollStrategy::Nearest);
    }

    pub fn selected(&self) -> Option<Route> {
        self.rows.get(self.cursor).map(|&i| {
            if self.route == Route::Press {
                Route::Source(i)
            } else {
                Route::Game(i)
            }
        })
    }
}
