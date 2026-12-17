//! Git Raccoon: a fast, friendly desktop Git client.

pub mod agent;
mod app;
pub mod bisect_view;
pub mod changelog;
pub mod commands;
pub mod crash;
mod emoji;
pub mod feedback;
pub mod forge;
pub mod forge_view;
pub mod format;
pub mod gpu;
mod highlight;
mod images;
pub mod network;
pub mod profiles;
pub mod repo_view;
pub mod scaling;
mod search;
pub mod settings;
mod task;
pub mod term;
pub mod terminal;
mod theme;
pub mod themes;
mod title_bar;
pub mod tools;
mod ui;
pub mod updates;

pub use app::App;

/// A line highlighted as the conflict views show it (tests).
pub fn highlight_line_for_tests(path: &str, text: &str) -> eframe::egui::text::LayoutJob {
    highlight::line(path, text, 13.0, false)
}
