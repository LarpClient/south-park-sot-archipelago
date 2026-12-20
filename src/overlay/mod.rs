//! Panel w grze. Insert: ustawienia, Delete: ukryj/pokaż.

mod comic;
mod draw;
mod i18n;
mod minimal;
mod retro;
mod model;
mod pages;
mod render;
mod ui;
mod qol;
mod skip;
mod theme;
mod window;
#[cfg(test)]
mod tests;

pub use window::start;

