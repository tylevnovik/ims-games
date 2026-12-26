//! Only the public JSON projection. This app never opens the pipeline's database.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize, Default)]
pub struct Meta {
    pub algorithm_version: String,
    pub build_timestamp: String,
    pub total_games: usize,
    pub total_sources: usize,
    pub total_reviews: usize,
    pub data_sources: Vec<Feed>,
}

#[derive(Debug, Deserialize)]
pub struct Feed {
    pub name: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct Game {
    pub game_id: String,
    pub title: String,
    pub release_year: Option<u16>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
    pub description: Option<String>,
    pub ims_raw: Option<f64>,
    pub ims_robust: Option<f64>,
    pub ims_calibrated: Option<f64>,
    pub ims_weighted: Option<f64>,
    pub review_count: usize,
}

impl Game {
    pub fn eligible(&self) -> bool {
        self.ims_weighted.is_some() && self.review_count >= crate::catalog::MIN_REVIEWS
    }
    pub fn scores(&self) -> [Option<f64>; 4] {
        [
            self.ims_weighted,
            self.ims_raw,
            self.ims_robust,
            self.ims_calibrated,
        ]
    }
}

#[derive(Debug, Deserialize)]
pub struct GameDetail {
    pub game_id: String,
    pub reviews: Vec<Review>,
    #[serde(default)]
    pub external_baselines: Vec<Baseline>,
}

#[derive(Debug, Default, Deserialize)]
pub struct Review {
    pub source_name: Option<String>,
    pub reviewer: Option<String>,
    pub score: Option<f64>,
    pub raw_score: Option<f64>,
    pub weight: Option<f64>,
    pub weight_explanation: Option<String>,
    pub url: Option<String>,
    pub date: Option<String>,
    pub language: Option<String>,
    pub platform: Option<String>,
    pub summary: Option<String>,
    pub positive_points: Option<String>,
    pub negative_points: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Baseline {
    pub source_platform: String,
    pub external_score: Option<f64>,
    pub external_user_score: Option<f64>,
    pub review_count: Option<usize>,
    pub source_url: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct Source {
    pub source_id: String,
    pub name: String,
    pub source_type: Option<String>,
    pub language: Option<String>,
    pub country_region: Option<String>,
    pub review_count: usize,
    pub mean_score: Option<f64>,
    pub base_weight: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct SourceDetail {
    pub source_id: String,
    pub metrics: Metrics,
    pub weights: Weights,
    pub recent_reviews: Vec<Recent>,
    pub genre_coverage: BTreeMap<String, usize>,
    pub platform_coverage: BTreeMap<String, usize>,
}

#[derive(Debug, Deserialize)]
pub struct Metrics {
    pub score_std: Option<f64>,
    pub score_bias: Option<f64>,
    pub discrimination_power: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct Weights {
    #[serde(default)]
    pub records: Vec<Weight>,
}

#[derive(Debug, Deserialize)]
pub struct Weight {
    pub genre: Option<String>,
    pub platform: Option<String>,
    pub base_weight: Option<f64>,
    pub context_weight: Option<f64>,
    pub confidence: Option<f64>,
    pub explanation: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Recent {
    pub game_title: String,
    pub game_id: String,
    pub score: Option<f64>,
    pub date: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Season {
    pub year: u16,
    pub awards: Vec<Award>,
}

#[derive(Debug, Deserialize)]
pub struct Award {
    pub show: String,
    pub winner: String,
    pub nominees: Vec<String>,
}

pub fn awards() -> Vec<Season> {
    serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/awards.json")))
        .expect("validated award data")
}
