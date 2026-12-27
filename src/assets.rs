use crate::theme;
use anyhow::Result;
use gpui::{AssetSource, SharedString, Svg, prelude::*, svg};
use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/embedded_icons.rs"));

/// Embedded application icon (256 px PNG) used for the in-app brand mark and
/// decoded into an RGBA buffer for the X11 window icon.
pub const APP_ICON_ASSET: &str = "branding/app-icon.png";
pub const APP_ICON_PNG: &[u8] = include_bytes!("../assets/app-icon-256.png");

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_ICON_ASSET {
            return Ok(Some(Cow::Borrowed(APP_ICON_PNG)));
        }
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

/// Decode the embedded app icon for the native window icon (X11 `_NET_WM_ICON`).
/// Wayland compositors map `app_id = "me.whynbnb.whaler"` to
/// `me.whynbnb.whaler.desktop` instead.
pub fn window_icon() -> Option<std::sync::Arc<image::RgbaImage>> {
    match image::load_from_memory_with_format(APP_ICON_PNG, image::ImageFormat::Png) {
        Ok(icon) => Some(std::sync::Arc::new(icon.to_rgba8())),
        Err(err) => {
            log::warn!("failed to decode embedded app icon: {err}");
            None
        }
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
