//! "Get packs online...": the pack library's packs for the game chosen in
//! the game library - ouro-ui's `get_packs` (the screen, the threads that
//! fetch, the marks of what is installed) with Quagmire's pictures. A
//! downloaded pack is installed as a file added by hand is
//! (`games::install_bytes`).

use ouro_ui::Rect;
use quagmire_data::pack::decode_png;

use crate::games::{GameId, scaled_into};
use crate::render::Canvas;

pub(crate) use ouro_ui::get_packs::{Here, size_text};

pub(crate) type GetPacks = ouro_ui::get_packs::GetPacks<GameId, Canvas>;

/// The picture in a PNG's bytes.
fn picture(png: &[u8]) -> Option<Canvas> {
    let image = decode_png(png).ok()?;
    let mut canvas = Canvas::new(image.width, image.height);
    for (k, pixel) in image.rgba.chunks_exact(4).enumerate() {
        canvas.rgb[k] = [pixel[0], pixel[1], pixel[2]];
    }
    Some(canvas)
}

/// The screen for `game`, the index on its way.
pub(crate) fn open(game: GameId) -> GetPacks {
    GetPacks::open(game, game.id(), game.name(), env!("CARGO_PKG_VERSION"), picture)
}

/// Draw the screen with `theme`; the chosen pack's preview as it has come
/// (black until then).
pub(crate) fn draw<T: ouro_ui::Theme<Surface = Canvas>>(shop: &mut GetPacks, theme: &T, canvas: &mut Canvas, screen: Rect) -> Vec<T::Text> {
    shop.draw(theme, canvas, screen, |canvas, r, shown| match shown {
        Some(picture) => scaled_into(canvas, r, picture),
        None => scaled_into(canvas, r, &Canvas::new(0, 0)),
    })
}
