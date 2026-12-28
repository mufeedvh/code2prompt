//! Reusable application components for the code2prompt CLI and TUI.

pub mod model;
mod token_map;
pub mod utils;
mod view;
mod widgets;
pub use token_map::display_token_map;
pub use widgets::render;
