use super::*;
use anyhow::{Context as _, Result, ensure};
use gpui_liquid_glass::{Settings, capture};

async fn ready(view: &Entity<Client>, cx: &mut AsyncApp) -> Result<()> {
    idle(view, cx).await?;
    let error = cx.update(|cx| view.read(cx).current.error.clone());
    ensure!(error.is_none(), "Loading failed: {error:?}");
    Ok(())
}

async fn idle(view: &Entity<Client>, cx: &mut AsyncApp) -> Result<()> {
    for _ in 0..1100 {
        if cx.update(|cx| {
            let v = view.read(cx);
            v.loading.is_none() && v.art.orbit.is_some() && v.art.peaks.is_some()
        }) {
            return Ok(());
        }
        cx.background_executor()
            .timer(std::time::Duration::from_millis(30))
            .await;
    }
    anyhow::bail!("Timeout waiting for published data")
}
pub fn run(location: Location, out: PathBuf) {
    let settings = Settings {
        mode: Mode::Light,
        motion: Motion::Reduced,
        ..Default::default()
    };
    capture::run_with_config(
        settings,
        WINDOW,
        move |w, cx| Client::new(location, Profile::default(), None, w, cx),
        async move |h, view, cx| {
            capture::fresh_output(&out)?;
            ready(&view, cx).await?;
            let frame = |name: &str, cx: &mut AsyncApp| {
                capture::settle(h, cx)?;
                capture::save_frame(h, out.join(format!("{name}.png")), cx)
            };
            let click = |name: &str, i, cx: &mut AsyncApp| {
                capture::checked_click(h, name, i, (25., 25.), cx)
            };
            let key = |name, cx: &mut AsyncApp| {
                cx.update(|cx| h.update(cx, |_, w, cx| capture::key(name, w, cx)))?
            };
            let route = |cx: &mut AsyncApp| cx.update(|cx| view.read(cx).current.route);
            let enter = |value: &str, cx: &mut AsyncApp| -> Result<()> {
                key("ctrl-f", cx)?;
                cx.update(|cx| {
                    h.update(cx, |_, w, cx| -> Result<()> {
                        let field = view.read(cx).query.clone();
                        ensure!(
                            field.focus_handle(cx).is_focused(w),
                            "Expected search focus"
                        );
                        field.update(cx, |input, cx| input.set_value(value.to_string(), w, cx));
                        Ok(())
                    })
                })??;
                capture::settle(h, cx)
            };
            let data = cx.update(|cx| view.read(cx).catalog.clone());
            let (hades, game) = data
                .games
                .iter()
                .enumerate()
                .find(|(_, g)| g.title == "Hades")
                .context("Replay needs the IMS snapshot containing Hades")?;
            let id = &game.game_id;
            let suite = std::env::var("IMS_SUITE").unwrap_or_default();
            ensure!(
                matches!(
                    suite.as_str(),
                    "" | "home" | "game" | "sections" | "filters" | "compare" | "edge" | "network"
                ),
                "Unknown IMS_SUITE"
            );
            ensure!(
                data.ranked.len() >= 3,
                "Replay needs at least three ranked games"
            );
            if suite.is_empty() || suite == "home" {
                frame("discover", cx)?;
                click("next", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.slide == 1));
                click("previous", 0, cx)?;
                click("theme", 0, cx)?;
                frame("discover-dark", cx)?;
                click("feature", 0, cx)?;
                ready(&view, cx).await?;
                ensure!(route(cx) == Route::Game(data.ranked[0]));
                click("back", 0, cx)?;
                ensure!(route(cx) == Route::Home);
                click("navigation", 2, cx)?;
                ensure!(route(cx) == Route::Library, "sidebar did not navigate");
                frame("library", cx)?;
                capture::resize(h, WINDOW.min_size, cx).await?;
                frame("library-compact", cx)?;
                key("end", cx)?;
                ensure!(
                    cx.update(|cx| view.read(cx).current.cursor + 1 == data.games.len()),
                    "Last entry"
                );
                key("home", cx)?;
                enter("definitely-not-a-title-000", cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.rows.is_empty()));
                frame("empty", cx)?;
                click("reset-empty", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.rows.len() == data.games.len()));
                capture::resize(h, WINDOW.initial_size, cx).await?;
            }
            if suite.is_empty() || suite == "game" {
                key("ctrl-2", cx)?;
                enter("Hades", cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.rows.contains(&hades)));
                click(&format!("save/{id}"), 0, cx)?;
                ensure!(
                    route(cx) == Route::Library
                        && cx.update(|cx| view.read(cx).prefs.saved.contains(id)),
                    "Bookmark must not open details"
                );
                click(&format!("compare/{id}"), 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).prefs.compare.contains(id)));
                click(&format!("record/{id}"), 0, cx)?;
                ready(&view, cx).await?;
                ensure!(route(cx) == Route::Game(hades));
                frame("game", cx)?;
                let (missing_index, missing_count) = cx
                    .update(|cx| {
                        let (_, counts) = view.read(cx).current.game.as_ref()?;
                        counts
                            .platforms
                            .iter()
                            .enumerate()
                            .find(|(_, (key, _))| key.is_empty())
                            .map(|(idx, (_, count))| (idx, *count))
                    })
                    .context("Hades should have reviews missing a platform")?;
                click("platforms", missing_index, cx)?;
                ensure!(
                    cx.update(|cx| {
                        let f = &view.read(cx).current;
                        f.tab == Tab::Reviews
                            && f.reviews.scope.platform.as_deref() == Some("")
                            && f.rows.len() == missing_count
                    }),
                    "Missing-platform chart must open the matching reviews"
                );
                frame("unreported", cx)?;
                click("game-tabs", 2, cx)?;
                click("trial-platform", 0, cx)?;
                capture::settle(h, cx)?;
                for _ in 0..=missing_index {
                    key("down", cx)?;
                }
                key("enter", cx)?;
                capture::settle(h, cx)?;
                ensure!(
                    cx.update(|cx| {
                        let f = &view.read(cx).current;
                        let reviews = &f.game.as_ref().unwrap().0.reviews;
                        let expected = f
                            .rows
                            .iter()
                            .filter(|&&i| reviews[i].score.is_some())
                            .count();
                        f.lens.scope.platform.as_deref() == Some("")
                            && f.lens.estimate(reviews, &data).count == expected
                    }),
                    "Trial and table must agree on missing-platform reviews"
                );
                click("reset-lens", 0, cx)?;
                click("game-tabs", 0, cx)?;
                click("languages", 0, cx)?;
                ensure!(
                    cx.update(|cx| {
                        let f = &view.read(cx).current;
                        let first = &f.game.as_ref().unwrap().1.languages[0];
                        f.reviews.scope.language.as_ref() == Some(&first.0)
                            && f.rows.len() == first.1
                    }),
                    "Translation must preserve the language code"
                );
                click("game-tabs", 0, cx)?;
                click("distribution", 9, cx)?;
                ensure!(
                    cx.update(|cx| {
                        let f = &view.read(cx).current;
                        f.tab == Tab::Reviews
                            && f.reviews.bin == Some(9)
                            && f.rows.len() == f.game.as_ref().unwrap().1.bins[9]
                    }),
                    "Count must match the 90–100 bucket"
                );
                let first = cx.update(|cx| view.read(cx).current.rows[0]);
                click(&format!("review/{first}"), 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.expanded == Some(first)));
                frame("reviews", cx)?;
                click("open-outlet", 0, cx)?;
                ready(&view, cx).await?;
                ensure!(matches!(route(cx), Route::Source(_)));
                frame("outlet", cx)?;
                key("alt-left", cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.expanded == Some(first)));
                click("reset-review", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.rows.len() == game.review_count));
                click("next-reviews", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.page == 1));
                click("game-tabs", 2, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.tab == Tab::Personal));
                capture::settle(h, cx)?;
                capture::checked_click(h, "trim", 1, (16., 12.), cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.lens.trim));
                click("outlet/0", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.lens.excluded.len() == 1));
                frame("personal", cx)?;
                enter("IGN", cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.outlet_query == "IGN"));
                capture::resize(h, WINDOW.min_size, cx).await?;
                frame("compact-personal", cx)?;
                capture::resize(h, WINDOW.initial_size, cx).await?;
                click("reset-lens", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.lens == Lens::default()));
                click("game-tabs", 0, cx)?;
                capture::resize(h, WINDOW.min_size, cx).await?;
                frame("compact-game", cx)?;
                click("back", 0, cx)?;
                ensure!(
                    route(cx) == Route::Library
                        && cx.update(|cx| view.read(cx).current.filters.query == "Hades")
                );
                capture::resize(h, WINDOW.initial_size, cx).await?;
            }
            if suite.is_empty() || suite == "sections" {
                key("ctrl-3", cx)?;
                ensure!(route(cx) == Route::Greatest);
                frame("greatest", cx)?;
                key("end", cx)?;
                frame("greatest-last", cx)?;
                key("ctrl-4", cx)?;
                ensure!(route(cx) == Route::Awards);
                frame("awards", cx)?;
                click("older", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.season == 1));
                frame("awards-2024", cx)?;
                click("award/0/0", 0, cx)?;
                ready(&view, cx).await?;
                ensure!(matches!(route(cx),Route::Game(i) if data.games[i].title=="Astro Bot"));
                click("back", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.season == 1));
                click("newer", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.season == 0));
                key("ctrl-5", cx)?;
                ensure!(route(cx) == Route::Press);
                frame("press", cx)?;
                enter("IGN", cx)?;
                let ign = *data.by_source.get("IGN").context("Replay needs IGN")?;
                click(&format!("record/{}", data.sources[ign].source_id), 0, cx)?;
                ready(&view, cx).await?;
                ensure!(route(cx) == Route::Source(ign));
                frame("publication", cx)?;
                key("end", cx)?;
                frame("weights", cx)?;
                key("home", cx)?;
                click("recent/0", 0, cx)?;
                ready(&view, cx).await?;
                ensure!(matches!(route(cx), Route::Game(_)));
                key("ctrl-8", cx)?;
                frame("guide", cx)?;
                click("materials", 1, cx)?;
                ensure!(cx.update(|cx| !appearance::current(cx).glass));
                click("lang-switch", 1, cx)?;
                ensure!(cx.update(|cx| view.read(cx).prefs.lang == Lang::En));
                click("modes", 2, cx)?;
                ensure!(cx.update(|cx| Palette::get(cx).dark));
                frame("guide-solid-en", cx)?;
                capture::resize(h, WINDOW.min_size, cx).await?;
                key("ctrl-4", cx)?;
                frame("compact-awards", cx)?;
                key("ctrl-1", cx)?;
                frame("compact-discover", cx)?;
                click("language", 0, cx)?;
                key("ctrl-8", cx)?;
                click("materials", 0, cx)?;
                capture::resize(h, WINDOW.initial_size, cx).await?;
            }
            if suite.is_empty() || suite == "compare" {
                key("ctrl-2", cx)?;
                if cx.update(|cx| view.read(cx).current.filters != Filters::default()) {
                    click("reset", 0, cx)?;
                }
                for &i in &data.ranked[..3] {
                    let id = &data.games[i].game_id;
                    let existing = cx.update(|cx| view.read(cx).prefs.compare.len());
                    click(&format!("compare/{id}"), 0, cx)?;
                    ensure!(
                        cx.update(|cx| view.read(cx).prefs.compare.len() == (existing + 1).min(3))
                    );
                }
                ensure!(route(cx) == Route::Library);
                key("ctrl-7", cx)?;
                ensure!(route(cx) == Route::Compare);
                frame("compare", cx)?;
                capture::resize(h, WINDOW.min_size, cx).await?;
                frame("compact-compare", cx)?;
                click("remove/1", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).prefs.compare.len() == 2));
                click("remove/1", 0, cx)?;
                click("remove/0", 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).prefs.compare.is_empty()));
                frame("compare-empty", cx)?;
                click("add-first", 0, cx)?;
                ensure!(route(cx) == Route::Library);
                if !cx.update(|cx| view.read(cx).prefs.saved.contains(id)) {
                    enter("Hades", cx)?;
                    click(&format!("save/{id}"), 0, cx)?;
                }
                key("ctrl-6", cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.rows == [hades]));
                frame("saved", cx)?;
                click(&format!("save/{id}"), 0, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.rows.is_empty()));
                click("reset-empty", 0, cx)?;
                ensure!(route(cx) == Route::Library);
                capture::resize(h, WINDOW.initial_size, cx).await?;
            }
            if suite.is_empty() || suite == "filters" {
                key("ctrl-2", cx)?;
                click("year", 0, cx)?;
                capture::settle(h, cx)?;
                frame("picker", cx)?;
                key("down", cx)?;
                key("enter", cx)?;
                capture::settle(h, cx)?;
                ensure!(
                    cx.update(|cx| view.read(cx).current.filters.year.is_some()),
                    "Year selection"
                );
                let before = cx.update(|cx| view.read(cx).current.rows.len());
                click("genre", 0, cx)?;
                capture::settle(h, cx)?;
                key("down", cx)?;
                key("escape", cx)?;
                capture::settle(h, cx)?;
                ensure!(
                    cx.update(|cx| view.read(cx).current.filters.genre.is_none()
                        && view.read(cx).current.rows.len() == before),
                    "Cancelled filter changed the library"
                );
                capture::checked_click(h, "ranked", 1, (16., 12.), cx)?;
                ensure!(cx.update(|cx| {
                    let f = &view.read(cx).current;
                    f.filters.ranked_only
                        && f.rows.len() < before
                        && f.rows.iter().all(|&i| data.games[i].eligible())
                }));
                frame("filtered", cx)?;
                click("reset", 0, cx)?;
                enter("Hades", cx)?;
                key("enter", cx)?;
                ready(&view, cx).await?;
                ensure!(
                    matches!(route(cx), Route::Game(_)),
                    "Enter should open the first search result"
                );
                key("alt-left", cx)?;
                ensure!(route(cx) == Route::Library);
                key("alt-right", cx)?;
                ensure!(matches!(route(cx), Route::Game(_)));
            }
            if suite.is_empty() || suite == "edge" {
                key("ctrl-8", cx)?;
                click("motion", 2, cx)?;
                ensure!(cx.update(|cx| view.read(cx).prefs.motion == Motion::Full));
                key("ctrl-k", cx)?;
                ensure!(route(cx) == Route::Library);
                enter("黑神话悟空", cx)?;
                let found = cx.update(|cx| view.read(cx).current.rows.clone());
                ensure!(found.len() == 1 && data.games[found[0]].title == "Black Myth: Wukong");
                let target = format!("record/{}", data.games[found[0]].game_id);
                frame("search-zh", cx)?;
                click(&target, 0, cx)?;
                key("alt-left", cx)?;
                ready(&view, cx).await?;
                ensure!(
                    route(cx) == Route::Library
                        && cx.update(|cx| view.read(cx).current.rows == found)
                );
                key("alt-right", cx)?;
                ready(&view, cx).await?;
                ensure!(route(cx) == Route::Game(found[0]));
                key("ctrl-d", cx)?;
                ensure!(cx.update(|cx| {
                    view.read(cx)
                        .prefs
                        .saved
                        .contains(&data.games[found[0]].game_id)
                }));
                enter("IGN", cx)?;
                ensure!(cx.update(|cx| {
                    let f = &view.read(cx).current;
                    f.tab == Tab::Reviews && f.reviews.query == "IGN" && !f.rows.is_empty()
                }));
                frame("find-review", cx)?;
                key("alt-left", cx)?;
                click("reset", 0, cx)?;
                capture::resize(h, WINDOW.min_size, cx).await?;
                click("sort-by", 0, cx)?;
                capture::settle(h, cx)?;
                key("down", cx)?;
                key("down", cx)?;
                key("enter", cx)?;
                capture::settle(h, cx)?;
                ensure!(cx.update(|cx| view.read(cx).current.filters.sort.field == Field::Robust));
                frame("compact-robust", cx)?;
                capture::resize(h, WINDOW.initial_size, cx).await?;
                key("ctrl-8", cx)?;
                let original = cx.update(|cx| view.read(cx).location.clone());
                let failed = Location::Local(out.join("missing.zip"));
                cx.update(|cx| view.update(cx, |v, cx| v.open(failed, cx)));
                ready(&view, cx).await?;
                ensure!(
                    cx.update(|cx| {
                        let v = view.read(cx);
                        v.notice.failure().is_some()
                            && v.location == original
                            && Arc::ptr_eq(&v.catalog, &data)
                            && v.current.route == Route::Guide
                    }),
                    "A failed replacement must preserve the live catalog"
                );
                frame("kept-data", cx)?;
                key("escape", cx)?;
                cx.update(|cx| view.update(cx, |v, cx| v.open(original, cx)));
                ready(&view, cx).await?;
                ensure!(
                    cx.update(|cx| {
                        let v = view.read(cx);
                        v.current.route == Route::Home
                            && v.back.is_empty()
                            && v.forward.is_empty()
                            && v.prefs.saved.contains(&data.games[found[0]].game_id)
                    }),
                    "Reload must drop stale history and preserve bookmarks"
                );
                frame("reloaded", cx)?;

                // Replace only the reader to simulate an indexed but missing detail.
                let good = cx.update(|cx| {
                    view.update(cx, |v, _| {
                        v.reader
                            .replace(Arc::new(Reader::Directory(out.join("missing"))))
                    })
                });
                click("feature", 0, cx)?;
                idle(&view, cx).await?;
                ensure!(cx.update(|cx| view.read(cx).current.error.is_some()));
                frame("missing-detail", cx)?;
                cx.update(|cx| view.update(cx, |v, _| v.reader = good));
                click("retry", 0, cx)?;
                ready(&view, cx).await?;
                ensure!(cx.update(|cx| view.read(cx).current.game.is_some()));
                capture::settle(h, cx)?;
                key("alt-left", cx)?;
                ensure!(route(cx) == Route::Home, "Keyboard navigation after Retry");

                // First launch with no usable data must provide a recovery path.
                cx.update(|cx| {
                    view.update(cx, |v, cx| {
                        v.catalog = Default::default();
                        v.forward.clear();
                        v.reader = None;
                        v.open(Location::Local(out.join("missing.zip")), cx);
                    })
                });
                idle(&view, cx).await?;
                capture::resize(h, WINDOW.min_size, cx).await?;
                frame("missing-data", cx)?;
                click("retry", 0, cx)?;
                idle(&view, cx).await?;
                ensure!(cx.update(|cx| view.read(cx).current.error.is_some()));
            }
            // Deliberately not part of the offline suite.
            if suite == "network" {
                let initial = cx.update(|cx| view.read(cx).location.clone());
                ensure!(
                    matches!(initial, Location::Local(_)),
                    "Start with a local snapshot"
                );
                key("ctrl-8", cx)?;
                click("load-web", 0, cx)?;
                ready(&view, cx).await?;
                ensure!(cx.update(|cx| view.read(cx).location == Location::Online));
                click("feature", 0, cx)?;
                ready(&view, cx).await?;
                ensure!(cx.update(|cx| view.read(cx).current.game.is_some()));
                frame("online-game", cx)?;
                key("ctrl-8", cx)?;
                frame("online-settings", cx)?;
                click("use-local", 0, cx)?;
                ready(&view, cx).await?;
                ensure!(cx.update(|cx| view.read(cx).location == initial));
            }
            Ok(())
        },
    );
}
