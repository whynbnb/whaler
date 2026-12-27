use crate::theme;
use anyhow::Result;
use gpui::{AssetSource, SharedString, Svg, prelude::*, svg};
use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/embedded_icons.rs"));

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(embedded_asset(path).map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec![])
    }
}

pub const FONT_SANS_REGULAR: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf");
pub const FONT_SANS_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf");
pub const FONT_SANS_ITALIC: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Italic.ttf");
pub const FONT_MONO_REGULAR: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
pub const FONT_MONO_BOLD: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf");

pub fn load_fonts(cx: &gpui::App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(FONT_SANS_REGULAR),
        Cow::Borrowed(FONT_SANS_SEMIBOLD),
        Cow::Borrowed(FONT_SANS_ITALIC),
        Cow::Borrowed(FONT_MONO_REGULAR),
        Cow::Borrowed(FONT_MONO_BOLD),
    ];
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("[whaler] failed to load embedded fonts: {err:#}");
    }
}

/// Monochrome, GPU-tinted icon from the embedded Lucide set (or the whale mark).
pub fn icon(name: &str) -> Svg {
    let path = format!("icons/{name}.svg");
    match embedded_asset(&path) {
        Some(bytes) => svg().data(bytes).flex_none().text_color(theme::text()),
        None => svg()
            .path(SharedString::from(path))
            .flex_none()
            .text_color(theme::text()),
    }
}
