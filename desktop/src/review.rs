use crate::{
    catalog::{Catalog, Field, Sort, normalize, platform_name},
    records::{GameDetail, Review},
};
use std::collections::{BTreeMap, HashSet};

pub const LARGE: usize = 1_000;
pub const SMALL: usize = 100;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Criteria {
    pub language: Option<String>,
    pub platform: Option<String>,
}

impl Criteria {
    fn matches(&self, r: &Review) -> bool {
        self.language
            .as_deref()
            .is_none_or(|lang| lang == r.language.as_deref().unwrap_or(""))
            && self
                .platform
                .as_ref()
                .is_none_or(|p| platforms(r).any(|v| v == p))
    }
}

/// An empty label groups missing values. None on Criteria means all values,
/// while Some("") filters for reviews without a reported platform or language.
pub fn platforms(review: &Review) -> impl Iterator<Item = &str> {
    let mut values = review
        .platform
        .as_deref()
        .unwrap_or("")
        .split('|')
        .map(platform_name)
        .filter(|p| !p.is_empty())
        .peekable();
    let missing = values.peek().is_none().then_some("");
    values.chain(missing)
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Lens {
    pub scope: Criteria,
    pub trim: bool,
    pub lower_large: bool,
    pub raise_small: bool,
    pub excluded: HashSet<String>,
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct ReviewFilter {
    pub scope: Criteria,
    pub query: String,
    pub bin: Option<usize>,
    pub sort: Sort,
}

fn bin(score: f64) -> usize {
    ((score / 10.) as usize).min(9)
}

pub fn bucket(i: usize) -> String {
    if i == 9 {
        "90–100".into()
    } else {
        format!("{}–<{}", i * 10, i * 10 + 10)
    }
}

impl ReviewFilter {
    pub fn results(&self, reviews: &[Review]) -> Vec<usize> {
        let query = normalize(&self.query);
        let mut ids: Vec<_> = reviews
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                self.scope.matches(r)
                    && self.bin.is_none_or(|i| r.score.map(bin) == Some(i))
                    && (query.is_empty()
                        || normalize(r.source_name.as_deref().unwrap_or("")).contains(&query)
                        || r.reviewer
                            .as_ref()
                            .is_some_and(|name| normalize(name).contains(&query)))
            })
            .map(|(i, _)| i)
            .collect();
        let s = self.sort;
        ids.sort_by(|&a, &b| {
            let (a, b) = (&reviews[a], &reviews[b]);
            match s.field {
                Field::Title => s.order(&a.source_name, &b.source_name),
                Field::Raw => s.number(a.raw_score, b.raw_score),
                Field::Weight => s.number(a.weight, b.weight),
                Field::Language => s.order(&a.language, &b.language),
                Field::Platform => s.order(&a.platform, &b.platform),
                Field::Date => s.order(&a.date, &b.date),
                _ => s.number(a.score, b.score),
            }
        });
        ids
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Estimate {
    pub score: Option<f64>,
    pub count: usize,
    pub outliers: usize,
}

impl Lens {
    /// The public reviews expose global weights. Context weights that went into
    /// the published IMS score are not recoverable from these individual rows.
    pub fn estimate(&self, reviews: &[Review], catalog: &Catalog) -> Estimate {
        let mut rows: Vec<_> = reviews
            .iter()
            .filter(|r| {
                self.scope.matches(r)
                    && !self
                        .excluded
                        .contains(r.source_name.as_deref().unwrap_or(""))
            })
            .filter_map(|r| r.score.map(|s| (s, r)))
            .collect();
        let before = rows.len();
        if self.trim && before >= 4 {
            rows.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (q1, q3) = (rows[before / 4].0, rows[before * 3 / 4].0);
            let d = (q3 - q1) * 1.5;
            rows.retain(|(score, _)| *score >= q1 - d && *score <= q3 + d);
        }
        let mut sum = 0.;
        let mut weights = 0.;
        for (score, r) in &rows {
            let mut weight = r.weight.filter(|v| *v > 0.).unwrap_or(1.);
            if let Some(&i) = r
                .source_name
                .as_ref()
                .and_then(|name| catalog.by_source.get(name))
            {
                let n = catalog.sources[i].review_count;
                if self.lower_large && n >= LARGE {
                    weight *= 0.8;
                }
                if self.raise_small && (1..SMALL).contains(&n) {
                    weight *= 1.1;
                }
            }
            sum += score * weight;
            weights += weight;
        }
        Estimate {
            score: if weights > 0. {
                Some(sum / weights)
            } else {
                None
            },
            count: rows.len(),
            outliers: before - rows.len(),
        }
    }
}

#[derive(Default, Debug)]
pub struct Counts {
    pub bins: [usize; 10],
    pub languages: Vec<(String, usize)>,
    pub platforms: Vec<(String, usize)>,
    pub outlets: Vec<String>,
}

pub fn descending(values: BTreeMap<String, usize>) -> Vec<(String, usize)> {
    let mut entries: Vec<_> = values.into_iter().collect();
    entries.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    entries
}

impl Counts {
    pub fn new(data: &GameDetail) -> Self {
        let mut bins = [0; 10];
        let (mut languages, mut systems, mut outlets) = (
            BTreeMap::new(),
            BTreeMap::new(),
            std::collections::BTreeSet::new(),
        );
        for r in &data.reviews {
            if let Some(s) = r.score {
                bins[bin(s)] += 1;
            }
            if let Some(name) = &r.source_name {
                outlets.insert(name.clone());
            }
            *languages
                .entry(r.language.clone().unwrap_or_default())
                .or_default() += 1;
            for p in platforms(r).collect::<HashSet<_>>() {
                *systems.entry(p.to_owned()).or_default() += 1;
            }
        }
        Self {
            bins,
            languages: descending(languages),
            platforms: descending(systems),
            outlets: outlets.into_iter().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::Source;

    fn rating(score: f64, name: &str) -> Review {
        Review {
            score: Some(score),
            source_name: Some(name.into()),
            platform: Some("PC| PS5".into()),
            language: Some("en".into()),
            ..Default::default()
        }
    }
    #[test]
    fn score_lens_is_empty_if_no_reviews_match() {
        let reviews = [rating(0., "a"), rating(100., "b"), Review::default()];
        let mut lens = Lens::default();
        let c = Catalog::default();
        assert_eq!(lens.estimate(&reviews, &c).score, Some(50.));
        lens.scope.platform = Some("PS5".into());
        lens.excluded.insert("b".into());
        assert_eq!(lens.estimate(&reviews, &c).score, Some(0.));
        lens.scope.language = Some("es".into());
        assert_eq!(lens.estimate(&reviews, &c).score, None);
    }
    #[test]
    fn remove_outliers_after_filtering_and_apply_weights() {
        let mut ratings = vec![
            rating(1., "a"),
            rating(77., "b"),
            rating(79., "b"),
            rating(80., "b"),
            rating(81., "c"),
        ];
        ratings[4].weight = Some(3.);
        let lens = Lens {
            trim: true,
            ..Default::default()
        };
        let result = lens.estimate(&ratings, &Catalog::default());
        assert_eq!(result.outliers, 1);
        assert_eq!(result.score, Some(479. / 6.));
    }
    #[test]
    fn only_change_the_selected_size_group() {
        let mut c = Catalog::default();
        for (name, count) in [("big", 1000), ("tiny", 20)] {
            c.by_source.insert(name.into(), c.sources.len());
            c.sources.push(Source {
                review_count: count,
                ..Default::default()
            });
        }
        let rows = [rating(100., "big"), rating(20., "tiny")];
        let lens = Lens {
            lower_large: true,
            raise_small: true,
            ..Default::default()
        };
        let score = lens.estimate(&rows, &c).score.unwrap();
        assert!((score - 102. / 1.9).abs() < 1e-8);
    }
    #[test]
    fn last_bucket_includes_100_and_never_counts_null() {
        let reviews = vec![
            rating(89.9, "A"),
            rating(90., "B"),
            rating(100., "C"),
            Review::default(),
        ];
        let data = GameDetail {
            game_id: "example".into(),
            reviews,
            external_baselines: vec![],
        };
        let counts = Counts::new(&data);
        assert_eq!(counts.bins[9], 2);
        assert_eq!(counts.bins.iter().sum::<usize>(), 3);
        let filter = ReviewFilter {
            bin: Some(9),
            ..Default::default()
        };
        assert_eq!(filter.results(&data.reviews), [2, 1]);
        assert_eq!(counts.platforms.len(), 3);
        assert_eq!(counts.platforms.last(), Some(&(String::new(), 1)));
    }

    #[test]
    fn unreported_platform_is_distinct_from_all_and_duplicate_codes_count_once() {
        let mut r = rating(90., "source");
        r.platform = Some("XBXS | Xbox Series X/S | PC".into());
        let mut unspecified = rating(55., "other");
        unspecified.platform = Some(" | ".into());
        let data = GameDetail {
            game_id: "example".into(),
            reviews: vec![r, unspecified],
            external_baselines: vec![],
        };
        let counts = Counts::new(&data);
        assert_eq!(counts.platforms.len(), 3);
        assert!(counts.platforms.iter().all(|(_, n)| *n == 1));
        let mut f = ReviewFilter::default();
        assert_eq!(f.results(&data.reviews), [0, 1]);
        f.scope.platform = Some(String::new());
        assert_eq!(f.results(&data.reviews), [1]);
        let lens = Lens {
            scope: f.scope,
            ..Default::default()
        };
        assert_eq!(
            lens.estimate(&data.reviews, &Catalog::default()).score,
            Some(55.)
        );
    }
}
