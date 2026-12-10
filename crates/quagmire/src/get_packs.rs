//! "Get packs online...": the pack library's mods for the game chosen in
//! the game library (ouro-ui's `online` screen), fetched by threads of
//! their own so the screen keeps drawing: the index when the screen
//! opens, a pack's preview when it is first chosen, a pack when the player
//! installs it (with progress; Escape stops it). The pack is then checked
//! and installed as a file added by hand is (`games::install_bytes`).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use ouro_pack::index::{Index, Pack, Release};
use ouro_pack::semver::Version;
use ouro_ui::Rect;
use ouro_ui::online::{Contents, Entry, Installed, Online};
use quagmire_data::pack::decode_png;

use crate::games::{GameId, scaled_into};
use crate::render::Canvas;

/// What a thread has to tell.
enum News {
    Index(Result<Index, String>),
    /// A preview's address and the picture (None: it could not be had)
    Preview(String, Option<Canvas>),
    /// Bytes downloaded so far, of how many
    Progress(u64, Option<u64>),
    Pack(Result<Vec<u8>, String>),
}

pub(crate) struct GetPacks {
    pub screen: Online,
    pub game: GameId,
    /// The packs the library offers for this game and this port
    offered: Vec<(Pack, Release)>,
    /// The previews by address: None while one is fetched or when it
    /// could not be
    previews: BTreeMap<String, Option<Canvas>>,
    news: Receiver<News>,
    sender: Sender<News>,
    /// Set to stop the download
    stop: Arc<AtomicBool>,
    /// The pack being downloaded
    downloading: Option<String>,
    /// A pack downloaded, installed on the next frame (once "Checking" is shown)
    downloaded: Option<Vec<u8>>,
}

/// A size as the screen shows it.
pub(crate) fn size_text(bytes: u64) -> String {
    if bytes < 1 << 20 { format!("{} KB", bytes.div_ceil(1 << 10)) } else { format!("{:.1} MB", bytes as f64 / (1 << 20) as f64) }
}

/// The picture in a PNG's bytes.
fn picture(png: &[u8]) -> Option<Canvas> {
    let image = decode_png(png).ok()?;
    let mut canvas = Canvas::new(image.width, image.height);
    for (k, pixel) in image.rgba.chunks_exact(4).enumerate() {
        canvas.rgb[k] = [pixel[0], pixel[1], pixel[2]];
    }
    Some(canvas)
}

/// The library's entries for `offered`, marked by what is installed
/// (`installed`: each pack's id and version); mods first, then by name.
fn entries(offered: &[(Pack, Release)], installed: &[(String, Version)]) -> Vec<Entry> {
    let mut list: Vec<Entry> = offered
        .iter()
        .map(|(pack, release)| {
            let here = installed.iter().find(|(id, _)| *id == pack.id).map(|(_, version)| version);
            Entry {
                id: pack.id.clone(),
                name: pack.name.clone(),
                version: release.version.to_string(),
                kind: match pack.kind {
                    ouro_pack::Kind::Mod => "Mod".to_string(),
                    ouro_pack::Kind::Levels => "Level pack".to_string(),
                },
                authors: pack.authors.join(", "),
                licence: pack.licence.clone(),
                size: size_text(release.size),
                description: pack.description.clone(),
                installed: match here {
                    None => Installed::No,
                    Some(version) if *version < release.version => Installed::Older(version.to_string()),
                    // this one, or one newer than the library's (from a file)
                    Some(_) => Installed::Yes,
                },
            }
        })
        .collect();
    list.sort_by_key(|entry| (entry.kind != "Mod", entry.name.to_lowercase()));
    list
}

impl GetPacks {
    /// The screen for `game`, the index on its way.
    pub(crate) fn open(game: GameId, game_name: &str) -> GetPacks {
        let (sender, news) = channel();
        let to_screen = sender.clone();
        std::thread::spawn(move || {
            let _ = to_screen.send(News::Index(ouro_pack::online::fetch_index()));
        });
        GetPacks {
            screen: Online::new(game_name, ouro_pack::online::SOURCE),
            game,
            offered: Vec::new(),
            previews: BTreeMap::new(),
            news,
            sender,
            stop: Arc::new(AtomicBool::new(false)),
            downloading: None,
            downloaded: None,
        }
    }

    /// The marks again, after an install (`installed` as for [`entries`]).
    pub(crate) fn refresh(&mut self, installed: &[(String, Version)]) {
        if matches!(self.screen.contents, Contents::Packs(_)) {
            self.screen.set_packs(entries(&self.offered, installed));
        }
    }

    /// What the threads have done since the last frame. Returns a pack
    /// downloaded, to be installed.
    pub(crate) fn poll(&mut self, installed: &[(String, Version)]) -> Option<Vec<u8>> {
        if let Some(bytes) = self.downloaded.take() {
            self.screen.busy = None;
            return Some(bytes);
        }
        while let Ok(news) = self.news.try_recv() {
            match news {
                News::Index(Ok(index)) => {
                    let port = Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_else(|_| Version::new(0, 0, 0));
                    self.offered = index.offered(self.game.id(), &port).into_iter().map(|(pack, release)| (pack.clone(), release.clone())).collect();
                    self.screen.set_packs(entries(&self.offered, installed));
                }
                News::Index(Err(error)) => {
                    eprintln!("pack library: {error}");
                    // "no connection to the pack library" -> "No connection to the pack library."
                    let mut letters = error.chars();
                    let sentence = letters.next().map(|first| first.to_uppercase().chain(letters).collect::<String>()).unwrap_or_default();
                    self.screen.contents = Contents::Failed(format!("{sentence}."));
                }
                News::Preview(url, picture) => {
                    self.previews.insert(url, picture);
                }
                News::Progress(read, total) => {
                    let name = self.downloading.clone().unwrap_or_default();
                    self.screen.busy = Some(match total {
                        Some(total) if total > 0 => format!("Downloading {name}: {} %", read * 100 / total),
                        _ => format!("Downloading {name}: {}", size_text(read)),
                    });
                }
                News::Pack(result) => {
                    let name = self.downloading.take().unwrap_or_default();
                    match result {
                        Ok(bytes) => {
                            self.screen.busy = Some(format!("Checking {name} ..."));
                            self.downloaded = Some(bytes);
                        }
                        Err(error) => {
                            eprintln!("downloading {name}: {error}");
                            self.screen.busy = None;
                            self.screen.message = Some(format!("Not installed: {error}"));
                        }
                    }
                }
            }
        }
        self.fetch_preview();
        None
    }

    fn release(&self, id: &str) -> Option<&(Pack, Release)> {
        self.offered.iter().find(|(pack, _)| pack.id == id)
    }

    /// Fetch the chosen pack's preview, if it has not been.
    fn fetch_preview(&mut self) {
        let Some(id) = self.screen.chosen().map(|entry| entry.id.clone()) else { return };
        let Some((_, release)) = self.release(&id).cloned() else { return };
        if self.previews.contains_key(&release.preview) {
            return;
        }
        self.previews.insert(release.preview.clone(), None);
        let sender = self.sender.clone();
        std::thread::spawn(move || {
            let shown = ouro_pack::online::fetch_preview(&release).ok().and_then(|png| picture(&png));
            let _ = sender.send(News::Preview(release.preview, shown));
        });
    }

    /// Download the pack `id`.
    pub(crate) fn download(&mut self, id: &str) {
        let Some((pack, release)) = self.release(id).cloned() else { return };
        self.screen.busy = Some(format!("Downloading {} ...", pack.name));
        self.screen.message = None;
        self.downloading = Some(pack.name);
        let (sender, stop) = (self.sender.clone(), self.stop.clone());
        std::thread::spawn(move || {
            let result = ouro_pack::online::fetch_pack(&release, |read, total| {
                let _ = sender.send(News::Progress(read, total));
                !stop.load(Ordering::Relaxed)
            });
            let _ = sender.send(News::Pack(result));
        });
    }

    /// Leaving the screen: a download stops.
    pub(crate) fn close(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Draw the screen with `theme`; the chosen pack's preview as it has
    /// come (black until then).
    pub(crate) fn draw<T: ouro_ui::Theme<Surface = Canvas>>(&mut self, theme: &T, canvas: &mut Canvas, screen: Rect) -> Vec<T::Text> {
        let (offered, previews) = (&self.offered, &self.previews);
        self.screen.draw(theme, canvas, screen, |canvas, r, entry| {
            let shown = entry.and_then(|entry| offered.iter().find(|(pack, _)| pack.id == entry.id)).and_then(|(_, release)| previews.get(&release.preview)?.as_ref());
            match shown {
                Some(picture) => scaled_into(canvas, r, picture),
                None => scaled_into(canvas, r, &Canvas::new(0, 0)),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered(id: &str, name: &str, kind: ouro_pack::Kind, version: &str) -> (Pack, Release) {
        let release = Release {
            version: version.parse().unwrap(),
            port: "^0.1".parse().unwrap(),
            size: 1500,
            sha256: String::new(),
            zip: String::new(),
            preview: format!("https://x/{id}.png"),
            approved: "2026-12-10".into(),
        };
        let pack = Pack {
            id: id.into(),
            name: name.into(),
            kind,
            authors: vec!["A".into(), "B".into()],
            licence: "CC0-1.0".into(),
            description: String::new(),
            homepage: None,
            game: "sammy".into(),
            versions: vec![release.clone()],
        };
        (pack, release)
    }

    #[test]
    fn entries_marked_and_sorted() {
        let list = [
            offered("levels", "A Level Pack", ouro_pack::Kind::Levels, "1.0.0"),
            offered("zeta", "Zeta", ouro_pack::Kind::Mod, "2.0.0"),
            offered("alpha", "alpha", ouro_pack::Kind::Mod, "1.0.0"),
        ];
        let installed = [("zeta".to_string(), Version::new(1, 5, 0)), ("alpha".to_string(), Version::new(1, 0, 0))];
        let shown = entries(&list, &installed);
        assert_eq!(shown.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["alpha", "zeta", "levels"]);
        assert_eq!(shown[0].installed, Installed::Yes);
        assert_eq!(shown[1].installed, Installed::Older("1.5.0".into()));
        assert_eq!(shown[2].installed, Installed::No);
        assert_eq!(shown[1].authors, "A, B");
        assert_eq!(shown[1].size, "2 KB");
        assert_eq!(size_text(3 << 20), "3.0 MB");
    }
}
