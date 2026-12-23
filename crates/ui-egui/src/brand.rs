//! The Patronus mark, drawn from the Patronus PDF icon SVG. The picture comes from the
//! framework's SVG source, which bounds the decode and draws nothing for bytes it cannot read.

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const MARK: &[u8] = include_bytes!("../../../assets/app-icon/patronuspdf.svg");

/// The square Patronus mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("Patronus".to_string(), MARK).extent(size).show(ui);
}
