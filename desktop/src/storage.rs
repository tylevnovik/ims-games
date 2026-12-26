use crate::{
    catalog::{Catalog, valid_id},
    records::{GameDetail, SourceDetail},
};
use anyhow::{Context, Result, bail, ensure};
use serde::de::DeserializeOwned;
use std::{
    env,
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

pub const WEBSITE: &str = "https://tylevnovik.github.io/ims-games";
const LIMIT: u64 = 32 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    Local(PathBuf),
    Online,
}

impl Location {
    pub fn discover() -> Self {
        if let Some(path) = env::var_os("IMS_DATA") {
            return Self::Local(path.into());
        }
        if let Ok(path) = env::current_exe()
            && let Some(dir) = path.parent()
        {
            let pack = dir.join("ims-data.zip");
            if pack.is_file() {
                return Self::Local(pack);
            }
            let json = dir.join("data");
            if json.join("meta.json").is_file() {
                return Self::Local(json);
            }
            // cargo run from a source checkout. Don't bake a developer path into the exe.
            if let Some(desktop) = dir.parent().and_then(Path::parent)
                && desktop.join("Cargo.toml").is_file()
            {
                let public = desktop.join("../site/public/data");
                if public.join("meta.json").is_file() {
                    return Self::Local(public);
                }
            }
        }
        Self::Online
    }

    fn reader(&self) -> Result<Reader> {
        Ok(match self {
            Self::Online => Reader::Remote(ureq::Agent::new_with_config(
                ureq::Agent::config_builder()
                    .https_only(true)
                    .tls_config(
                        TlsConfig::builder()
                            .provider(TlsProvider::NativeTls)
                            .root_certs(RootCerts::PlatformVerifier)
                            .build(),
                    )
                    .timeout_global(Some(Duration::from_secs(30)))
                    .build(),
            )),
            Self::Local(path) if path.is_dir() => Reader::Directory(path.clone()),
            Self::Local(path) => {
                let file =
                    File::open(path).with_context(|| format!("Cannot open {}", path.display()))?;
                let zip = ZipArchive::new(BufReader::new(file)).context("Invalid data ZIP")?;
                Reader::Archive(Box::new(Mutex::new(zip)))
            }
        })
    }

    pub fn open(&self) -> Result<(Arc<Catalog>, Arc<Reader>)> {
        let reader = self.reader()?;
        let index = Catalog::new(
            reader.json("meta.json")?,
            reader.json("games.json")?,
            reader.json("sources.json")?,
        )?;
        Ok((Arc::new(index), Arc::new(reader)))
    }
}

pub enum Reader {
    Directory(PathBuf),
    Archive(Box<Mutex<ZipArchive<BufReader<File>>>>),
    Remote(ureq::Agent),
}

fn bounded(reader: impl Read) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    reader.take(LIMIT + 1).read_to_end(&mut buf)?;
    ensure!(buf.len() as u64 <= LIMIT, "Document too large");
    Ok(buf)
}

impl Reader {
    fn read(&self, path: &str) -> Result<Vec<u8>> {
        match self {
            Self::Directory(root) => bounded(File::open(root.join(path))?),
            Self::Archive(zip) => {
                let mut zip = zip.lock().map_err(|_| anyhow::anyhow!("Closed archive"))?;
                let file = zip.by_name(path)?;
                bounded(file)
            }
            Self::Remote(agent) => {
                let response = agent.get(format!("{WEBSITE}/data/{path}")).call()?;
                bounded(response.into_body().into_reader())
            }
        }
    }
    fn json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let bytes = self
            .read(path)
            .with_context(|| format!("Cannot load {path}"))?;
        serde_json::from_slice(&bytes).with_context(|| format!("Invalid JSON in {path}"))
    }
    pub fn game(&self, id: &str) -> Result<GameDetail> {
        ensure!(valid_id(id), "Invalid game ID");
        let g: GameDetail = self.json(&format!("games/{id}.json"))?;
        ensure!(g.game_id == id, "Game ID mismatch");
        Ok(g)
    }
    pub fn source(&self, id: &str) -> Result<SourceDetail> {
        ensure!(valid_id(id), "Invalid publication ID");
        let s: SourceDetail = self.json(&format!("sources/{id}.json"))?;
        ensure!(s.source_id == id, "Publication ID mismatch");
        Ok(s)
    }
}

// Never extract paths from an archive or copy extras from a working directory.
pub fn pack(location: &Location, destination: &Path) -> Result<()> {
    let Location::Local(root) = location else {
        bail!("--pack needs a local data directory")
    };
    ensure!(
        root.is_dir(),
        "--pack needs a directory from the site export"
    );
    let (catalog, reader) = location.open()?;
    ensure!(
        !destination.try_exists()?,
        "Choose a new output path for {}",
        destination.display()
    );
    // Build beside the destination. An interrupted or malformed export must not
    // be mistaken for the automatically discovered snapshot on the next launch.
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    let mut writer = ZipWriter::new(BufWriter::new(temp.as_file_mut()));
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(4));
    let names = ["meta.json", "games.json", "sources.json"]
        .into_iter()
        .map(String::from)
        .chain(
            catalog
                .games
                .iter()
                .map(|g| format!("games/{}.json", g.game_id)),
        )
        .chain(
            catalog
                .sources
                .iter()
                .map(|s| format!("sources/{}.json", s.source_id)),
        );
    for name in names {
        let bytes = reader
            .read(&name)
            .with_context(|| format!("Cannot read {name}"))?;
        writer.start_file(&name, options)?;
        writer.write_all(&bytes)?;
    }
    writer.finish()?.flush()?;
    temp.as_file().sync_all()?;
    check(&Location::Local(temp.path().to_owned()))?;
    temp.persist_noclobber(destination)
        .with_context(|| format!("Could not publish {}", destination.display()))?;
    println!(
        "{} bytes · {}",
        fs::metadata(destination)?.len(),
        destination.display()
    );
    Ok(())
}

pub fn check(location: &Location) -> Result<()> {
    let start = Instant::now();
    let (c, reader) = location.open()?;
    println!(
        "{} games · {} sources · {} reviews · {} ranked · index in {:?}",
        c.games.len(),
        c.sources.len(),
        c.meta.total_reviews,
        c.ranked.len(),
        start.elapsed()
    );
    println!(
        "IMS {} / {}",
        c.meta.algorithm_version, c.meta.build_timestamp
    );
    for season in &c.seasons {
        for award in &season.awards {
            let title = &award.winner;
            if !c.award_games.contains_key(&(season.year, title.clone())) {
                println!("Unlinked winner: {} {} {title}", season.year, award.show);
            }
        }
    }
    if *location == Location::Online {
        // Never issue thousands of requests to GitHub Pages as a smoke test.
        let game = reader.game(&c.games[*c.ranked.first().unwrap_or(&0)].game_id)?;
        if let Some(source) = c.sources.first() {
            reader.source(&source.source_id)?;
        }
        println!(
            "Online sample: {} · {} reviews",
            game.game_id,
            game.reviews.len()
        );
    } else {
        let mut total = 0;
        for g in &c.games {
            let data = reader.game(&g.game_id)?;
            total += data.reviews.len();
            let valid = data.reviews.iter().filter(|r| r.score.is_some()).count();
            ensure!(
                valid == g.review_count,
                "{} has {valid} scores but reported {}",
                g.game_id,
                g.review_count
            );
        }
        for s in &c.sources {
            reader.source(&s.source_id)?;
        }
        ensure!(
            total == c.meta.total_reviews,
            "Expected {} reviews, found {total}",
            c.meta.total_reviews
        );
        println!(
            "All game and publication documents checked in {:?}",
            start.elapsed()
        );
    }
    Ok(())
}

pub fn web_url(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url.trim()).ok()?;
    (matches!(parsed.scheme(), "http" | "https")
        && parsed.host_str().is_some()
        && parsed.username().is_empty()
        && parsed.password().is_none())
    .then(|| parsed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn data_cannot_open_local_files_or_inject_commands() {
        for bad in [
            "file:///C:/a",
            "javascript:alert(1)",
            "https://name:pass@host/",
            r"C:\file",
            "",
        ] {
            assert!(web_url(bad).is_none());
        }
        assert!(web_url("https://example.org/review").is_some());
        let reader = Reader::Directory(PathBuf::new());
        assert!(
            reader
                .game("../outside")
                .unwrap_err()
                .to_string()
                .contains("Invalid game ID")
        );
    }
    #[test]
    fn pack_is_validated_atomic_and_never_copies_unindexed_files() {
        let root = tempfile::tempdir().unwrap();
        let data = root.path();
        let src = Location::Local(data.into());
        let destination = data.join("ims-data.zip");
        fs::write(data.join("meta.json"), br#"{"total_games":1,"total_sources":0,
            "total_reviews":1,"build_timestamp":"2026-06-11","algorithm_version":"1","data_sources":[]}"#).unwrap();
        fs::write(
            data.join("games.json"),
            br#"[{"game_id":"one","title":"First","review_count":1}]"#,
        )
        .unwrap();
        fs::write(data.join("sources.json"), "[]").unwrap();
        fs::write(data.join("notes.txt"), "unrelated").unwrap();
        fs::create_dir(data.join("games")).unwrap();
        let file = data.join("games/one.json");
        assert!(pack(&src, &destination).is_err());
        assert!(!destination.exists());
        for invalid in [
            r#"{"game_id":"other","reviews":[{"score":85}]}"#,
            r#"{"game_id":"one","reviews":[]}"#,
        ] {
            fs::write(&file, invalid).unwrap();
            assert!(pack(&src, &destination).is_err());
            assert!(!destination.exists());
        }
        fs::write(&file, br#"{"game_id":"one","reviews":[{"score":85}]}"#).unwrap();
        pack(&src, &destination).unwrap();
        let original = fs::read(&destination).unwrap();
        assert!(pack(&src, &destination).is_err());
        assert_eq!(original, fs::read(&destination).unwrap());
        let reader = Location::Local(destination).reader().unwrap();
        assert_eq!(reader.game("one").unwrap().reviews[0].score, Some(85.));
        assert!(reader.read("notes.txt").is_err());
    }

    #[test]
    fn missing_explicit_data_is_an_error_not_an_online_fallback() {
        assert!(
            Location::Local(PathBuf::from("does-not-exist.zip"))
                .open()
                .is_err()
        );
    }
}
