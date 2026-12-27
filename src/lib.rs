/// Reverse-DNS application identifier used for Wayland/X11 app_id, desktop entries,
/// package metadata, and the Windows AppUserModelID.
pub const APP_ID: &str = "me.whynbnb.whaler";
pub const APP_NAME: &str = "Whaler";

pub mod actions;
pub mod app;
pub mod assets;
pub mod backend;
pub mod charts;
pub mod i18n;
mod i18n_en;
pub mod input;
pub mod theme;
pub mod views;
pub mod widgets;
