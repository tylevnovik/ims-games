use crate::records::{Game, Meta, Season, Source, awards};
use anyhow::{Result, ensure};
use std::{
    cmp::Ordering,
    collections::{BTreeSet, HashMap, HashSet},
};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub const MIN_REVIEWS: usize = 75;

/// The same article can be reached through the library, awards or a publication.
/// UI indices are valid only inside one immutable catalog. Persist IDs, never rows.
#[derive(Default)]
pub struct Catalog {
    pub meta: Meta,
    pub games: Vec<Game>,
    pub sources: Vec<Source>,
    pub seasons: Vec<Season>,
    pub by_id: HashMap<String, usize>,
    pub by_source: HashMap<String, usize>,
    pub ranked: Vec<usize>,
    pub years: Vec<u16>,
    pub genres: Vec<String>,
    pub platforms: Vec<String>,
    pub award_games: HashMap<(u16, String), usize>,
    pub varied_source_types: bool,
    pub has_regions: bool,
    pub max_source_count: usize,
    pub chinese_names: Vec<Option<&'static str>>,
    game_terms: Vec<String>,
    source_terms: Vec<String>,
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Filters {
    pub query: String,
    pub year: Option<u16>,
    pub genre: Option<String>,
    pub platform: Option<String>,
    pub ranked_only: bool,
    pub sort: Sort,
}

#[derive(Default, Debug, Copy, Clone, PartialEq, Eq)]
pub struct Sort {
    pub field: Field,
    pub ascending: bool,
}

#[derive(Default, Debug, Copy, Clone, PartialEq, Eq)]
pub enum Field {
    Title,
    Year,
    Count,
    #[default]
    Weighted,
    Raw,
    Robust,
    Calibrated,
    Language,
    Region,
    Kind,
    Mean,
    Weight,
    Date,
    Platform,
}

impl Sort {
    pub fn toggle(&mut self, field: Field) {
        self.ascending = if self.field == field {
            !self.ascending
        } else {
            matches!(
                field,
                Field::Title | Field::Language | Field::Region | Field::Kind | Field::Platform
            )
        };
        self.field = field;
    }

    pub fn order<T: Ord>(&self, a: T, b: T) -> Ordering {
        if self.ascending { a.cmp(&b) } else { b.cmp(&a) }
    }

    pub fn number(&self, a: Option<f64>, b: Option<f64>) -> Ordering {
        let ord = a.unwrap_or(-1.).total_cmp(&b.unwrap_or(-1.));
        if self.ascending { ord } else { ord.reverse() }
    }

    fn compare_game(&self, a: &Game, b: &Game) -> Ordering {
        match self.field {
            Field::Title => self.order(&a.title, &b.title),
            Field::Year => self.order(a.release_year, b.release_year),
            Field::Count => self.order(a.review_count, b.review_count),
            field => {
                // Website ranking.ts: eligibility always wins, even on ascending sort.
                if a.eligible() != b.eligible() {
                    return b.eligible().cmp(&a.eligible());
                }
                if !a.eligible() && a.review_count != b.review_count {
                    return self.order(a.review_count, b.review_count);
                }
                let score = |g: &Game| match field {
                    Field::Raw => g.ims_raw,
                    Field::Robust => g.ims_robust,
                    Field::Calibrated => g.ims_calibrated,
                    _ => g.ims_weighted,
                };
                self.number(score(a), score(b))
            }
        }
    }

    pub fn compare_source(&self, a: &Source, b: &Source) -> Ordering {
        match self.field {
            Field::Title => self.order(&a.name, &b.name),
            Field::Mean => self.number(a.mean_score, b.mean_score),
            Field::Weight => self.number(a.base_weight, b.base_weight),
            Field::Language => self.order(&a.language, &b.language),
            Field::Region => self.order(&a.country_region, &b.country_region),
            Field::Kind => self.order(&a.source_type, &b.source_type),
            _ => self.order(a.review_count, b.review_count),
        }
    }
}

pub fn normalize(value: &str) -> String {
    value
        .nfkd()
        .filter(|c| !is_combining_mark(*c) && !matches!(c, '\'' | '’'))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn aliases() -> HashMap<&'static str, (&'static str, &'static str)> {
    include_str!("../assets/search-names.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|s| {
            let mut entry = s.split('\t');
            let (key, zh) = (
                entry.next().unwrap(),
                entry.next().expect("missing Chinese alias"),
            );
            (key, (zh, entry.next().unwrap_or("")))
        })
        .collect()
}

pub fn readable(label: &str) -> bool {
    !label.trim().is_empty() && !(label.len() == 24 && label.bytes().all(|c| c.is_ascii_hexdigit()))
}

pub fn platform_name(name: &str) -> &str {
    match name.trim() {
        "PlayStation 5" => "PS5",
        "PlayStation 4" => "PS4",
        "PlayStation 3" => "PS3",
        "PlayStation 2" => "PS2",
        "PlayStation Vita" => "Vita",
        "Nintendo Switch" => "Switch",
        "Wii-U" => "Wii U",
        "XBXS" => "Xbox Series X/S",
        "XB1" => "Xbox One",
        other => other,
    }
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

fn find_award(
    year: u16,
    title: &str,
    games: &[Game],
    keys: &HashMap<String, Vec<usize>>,
) -> Option<usize> {
    // Require a real title match. A shared prefix can point to a sequel or a DLC.
    let key = normalize(title);
    let variants = match key.as_str() {
        "doom" | "resident evil 4" | "god of war" | "spider man" => {
            vec![format!("{key} {year}"), key]
        }
        "hearthstone" => vec![key, "hearthstone heroes of warcraft".into()],
        "marvels spider man" => vec![key, "spider man 2018".into()],
        "alan wake 2" => vec![key, "alan wake ii".into()],
        "helldivers 2" => vec![key, "helldivers ii".into()],
        "pubg battlegrounds" => vec![key, "playerunknowns battlegrounds".into()],
        _ => vec![key],
    };
    variants
        .iter()
        .filter_map(|k| keys.get(k))
        .flatten()
        .copied()
        .filter(|&i| games[i].release_year.is_none_or(|v| v.abs_diff(year) <= 1))
        .min_by_key(|&i| {
            (
                games[i].release_year.map(|v| v.abs_diff(year)).unwrap_or(2),
                std::cmp::Reverse(games[i].review_count),
            )
        })
}

impl Catalog {
    pub fn new(meta: Meta, mut games: Vec<Game>, sources: Vec<Source>) -> Result<Self> {
        ensure!(
            games.len() == meta.total_games && sources.len() == meta.total_sources,
            "Index counts differ from meta.json"
        );
        ensure!(!games.is_empty(), "No games in this snapshot");
        let mut by_id = HashMap::new();
        let mut by_source = HashMap::new();
        let mut keys: HashMap<String, Vec<usize>> = HashMap::new();
        let (mut years, mut genres, mut platforms) =
            (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let names = aliases();
        let mut chinese_names = Vec::with_capacity(games.len());
        let mut game_terms = Vec::with_capacity(games.len());
        let mut ranked = Vec::new();
        for (i, g) in games.iter_mut().enumerate() {
            ensure!(
                valid_id(&g.game_id) && by_id.insert(g.game_id.clone(), i).is_none(),
                "Invalid or duplicate game ID"
            );
            g.genres.retain(|s| readable(s));
            g.platforms = g
                .platforms
                .iter()
                .map(|p| platform_name(p).to_owned())
                .filter(|p| readable(p))
                .collect();
            g.platforms.sort();
            g.platforms.dedup();
            years.extend(g.release_year);
            genres.extend(g.genres.iter().cloned());
            platforms.extend(g.platforms.iter().cloned());
            if g.release_year.is_some() && g.eligible() {
                ranked.push(i);
            }
            let key = normalize(&g.title);
            keys.entry(key.clone()).or_default().push(i);
            let mut terms = key;
            // Aliases are a reader convenience. Award links and scores still
            // refer to the original game title and publication ID.
            let alias = names.get(g.title.as_str());
            chinese_names.push(alias.map(|v| v.0));
            if let Some((zh, extra)) = alias {
                let display = normalize(zh);
                terms.push_str(&format!(
                    " {display} {} {}",
                    display.replace(' ', ""),
                    normalize(extra)
                ));
            }
            for extra in [g.developer.as_deref(), g.publisher.as_deref()]
                .into_iter()
                .flatten()
            {
                terms.push(' ');
                terms.push_str(&normalize(extra));
            }
            game_terms.push(terms);
        }
        let mut source_terms = Vec::with_capacity(sources.len());
        let mut source_ids = HashSet::with_capacity(sources.len());
        let mut has_regions = false;
        let mut varied_source_types = false;
        let mut max_source_count = 0;
        for (i, s) in sources.iter().enumerate() {
            ensure!(
                valid_id(&s.source_id)
                    && source_ids.insert(s.source_id.as_str())
                    && by_source.insert(s.name.clone(), i).is_none(),
                "Invalid or duplicate publication"
            );
            has_regions |= s.country_region.as_deref().is_some_and(readable);
            varied_source_types |= s.source_type != sources[0].source_type;
            max_source_count = max_source_count.max(s.review_count);
            source_terms.push(normalize(&s.name));
        }
        ranked.sort_by(|&a, &b| Sort::default().compare_game(&games[a], &games[b]));
        let mut seasons = awards();
        seasons.sort_by_key(|s| std::cmp::Reverse(s.year));
        let mut award_games = HashMap::new();
        for season in &seasons {
            for award in &season.awards {
                for title in std::iter::once(&award.winner).chain(award.nominees.iter()) {
                    if let Some(i) = find_award(season.year, title, &games, &keys) {
                        award_games.insert((season.year, title.clone()), i);
                    }
                }
            }
        }
        Ok(Self {
            meta,
            games,
            sources,
            seasons,
            by_id,
            by_source,
            ranked,
            award_games,
            game_terms,
            source_terms,
            has_regions,
            varied_source_types,
            max_source_count,
            chinese_names,
            years: years.into_iter().rev().collect(),
            genres: genres.into_iter().collect(),
            platforms: platforms.into_iter().collect(),
        })
    }

    pub fn library(&self, f: &Filters, saved: Option<&HashSet<String>>) -> Vec<usize> {
        let q = normalize(&f.query);
        let words: Vec<_> = q.split_whitespace().collect();
        let literal = f.query.trim();
        let mut ids: Vec<_> = self
            .games
            .iter()
            .enumerate()
            .filter(|(i, g)| {
                saved.is_none_or(|s| s.contains(&g.game_id))
                    && (!f.ranked_only || g.eligible())
                    && (f.year.is_none() || g.release_year == f.year)
                    && f.genre
                        .as_ref()
                        .is_none_or(|genre| g.genres.contains(genre))
                    && f.platform
                        .as_ref()
                        .is_none_or(|platform| g.platforms.contains(platform))
                    && if words.is_empty() {
                        literal.is_empty() || g.title.contains(literal)
                    } else {
                        words.iter().all(|t| self.game_terms[*i].contains(t))
                    }
            })
            .map(|(i, _)| i)
            .collect();
        ids.sort_by(|&a, &b| f.sort.compare_game(&self.games[a], &self.games[b]));
        ids
    }

    pub fn publications(&self, query: &str, sort: Sort) -> Vec<usize> {
        let q = normalize(query);
        let words: Vec<_> = q.split_whitespace().collect();
        let mut ids: Vec<_> = (0..self.sources.len())
            .filter(|&i| {
                if words.is_empty() {
                    query.trim().is_empty() || self.sources[i].name.contains(query.trim())
                } else {
                    words.iter().all(|t| self.source_terms[i].contains(t))
                }
            })
            .collect();
        ids.sort_by(|&a, &b| sort.compare_source(&self.sources[a], &self.sources[b]));
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str, title: &str, count: usize, score: f64) -> Game {
        Game {
            game_id: id.into(),
            title: title.into(),
            release_year: Some(2023),
            review_count: count,
            ims_weighted: Some(score),
            ..Default::default()
        }
    }
    #[test]
    fn ascending_does_not_promote_tiny_samples() {
        let mut games = vec![
            game("a", "One", 74, 99.),
            game("b", "Two", 75, 71.),
            game("c", "Three", 2, 95.),
            game("d", "Four", 90, 90.),
        ];
        games[3].release_year = None;
        let catalog = Catalog::new(
            Meta {
                total_games: 4,
                ..Default::default()
            },
            games,
            vec![],
        )
        .unwrap();
        assert_eq!(catalog.ranked, [1]);
        let mut f = Filters::default();
        assert_eq!(catalog.library(&f, None), [3, 1, 0, 2]);
        f.sort.toggle(Field::Weighted);
        assert_eq!(catalog.library(&f, None), [1, 3, 2, 0]);
        f.ranked_only = true;
        assert_eq!(catalog.library(&f, None), [1, 3]);
    }
    #[test]
    fn stable_id_and_unicode_across_filters() {
        let mut games = vec![
            game("a", "Pokémon: 星", 82, 93.),
            game("b", "Pokémon: 星", 100, 99.),
        ];
        games[0].platforms = vec!["Nintendo Switch".into()];
        games[0].genres = vec!["6699556a534cfd6134a078dc".into(), "RPG".into()];
        let c = Catalog::new(
            Meta {
                total_games: 2,
                ..Default::default()
            },
            games,
            vec![],
        )
        .unwrap();
        let mut f = Filters {
            query: "星 pokemon".into(),
            ..Default::default()
        };
        assert_eq!(c.library(&f, None), [1, 0]);
        let saved = HashSet::from(["a".into()]);
        assert_eq!(c.library(&f, Some(&saved)), [0]);
        f.platform = Some("Switch".into());
        assert_eq!(c.library(&f, None), [0]);
        assert_eq!(c.genres, ["RPG"]);
        f.genre = Some("Action".into());
        assert!(c.library(&f, None).is_empty());
    }
    #[test]
    fn chinese_aliases_resolve_to_the_original_record() {
        let names = aliases();
        assert_eq!(
            names.len(),
            include_str!("../assets/search-names.tsv")
                .lines()
                .filter(|s| !s.starts_with('#') && !s.is_empty())
                .count()
        );
        let games = vec![
            game("x", "Black Myth: Wukong", 88, 80.),
            game("y", "Baldur's Gate 3", 99, 91.),
            game("z", "Elden Ring", 101, 94.),
        ];
        let c = Catalog::new(
            Meta {
                total_games: 3,
                ..Default::default()
            },
            games,
            vec![],
        )
        .unwrap();
        for (query, index) in [
            ("黑神话悟空", 0),
            ("黑神话：悟空", 0),
            ("博德之门3", 1),
            ("bg3", 1),
            ("老头环", 2),
        ] {
            assert_eq!(
                c.library(
                    &Filters {
                        query: query.into(),
                        ..Default::default()
                    },
                    None
                ),
                [index]
            );
        }
        assert!(
            c.library(
                &Filters {
                    query: "+++ ".into(),
                    ..Default::default()
                },
                None
            )
            .is_empty()
        );
    }
    #[test]
    fn never_link_an_award_to_a_sequel_by_prefix() {
        let c = Catalog::new(
            Meta {
                total_games: 1,
                ..Default::default()
            },
            vec![game("h", "Hades II", 155, 92.)],
            vec![],
        )
        .unwrap();
        assert!(!c.award_games.contains_key(&(2020, "Hades".into())));
        assert!(
            c.seasons
                .iter()
                .any(|s| s.year == 2025 && s.awards.len() == 3)
        );
        assert!(!valid_id("../games"));
        assert!(!valid_id("a?b"));
    }
}
