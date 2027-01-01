mod common;
mod row1;
mod row2;
mod row3;
mod row4;

use super::canvas::Canvas;

pub type CardFn = fn(&mut Canvas);
pub type CardEntry = (&'static str, CardFn);

/// The twelve reference-board cards, in reading order.
pub const CARDS: &[CardEntry] = &[
    ("01-ride", row1::ride),
    ("02-rings", row1::rings),
    ("03-transit", row1::transit),
    ("04-wallet", row2::wallet),
    ("05-audiobook", row2::audiobook),
    ("06-equalizer", row2::equalizer),
    ("07-quest", row3::quest),
    ("08-music", row3::music_circles),
    ("09-tennis", row3::tennis),
    ("10-voice", row4::voice),
    ("11-uv", row4::uv),
    ("12-washer", row4::washer),
];
