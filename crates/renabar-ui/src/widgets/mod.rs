//! Reference-board widget design system and gallery.
#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

mod artwork;
mod canvas;
mod cards;
mod components;
mod gallery;
mod icons;
mod live;
pub(crate) mod math;
mod pages;
pub(crate) mod theme;

pub use gallery::{render_all, render_gallery};
pub use live::render_live;
