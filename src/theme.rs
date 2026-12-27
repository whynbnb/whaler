use gpui::{Rgba, rgb};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

pub const FONT_SANS: &str = "IBM Plex Sans";
pub const FONT_MONO: &str = "JetBrains Mono";

/// Sans-serif CJK fallbacks, in priority order. GPUI's default cosmic-text
/// fallback can pick a serif CJK face when the primary IBM Plex Sans lacks
/// Han glyphs, so the UI root pins an explicit sans-serif chain instead.
pub const CJK_SANS_FALLBACKS: &[&str] = &[
    "Noto Sans CJK SC",
    "Noto Sans SC",
    "Source Han Sans SC",
    "Source Han Sans CN",
    "WenQuanYi Micro Hei",
    "PingFang SC",
    "Hiragino Sans GB",
    "Microsoft YaHei UI",
    "Microsoft YaHei",
    "Noto Sans CJK TC",
    "Noto Sans CJK JP",
    "Noto Sans CJK KR",
    "Noto Sans CJK HK",
    "Noto Sans",
    "DejaVu Sans",
];

/// Primary UI sans font plus explicit sans-serif CJK fallbacks.
pub fn sans_font() -> gpui::Font {
    let mut font = gpui::font(FONT_SANS);
    font.fallbacks = Some(gpui::FontFallbacks::from_fonts(
        CJK_SANS_FALLBACKS
            .iter()
            .map(|name| (*name).to_string())
            .collect(),
    ));
    font
}

/// User-facing theme preference, persisted in `AppConfig`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

/// Concrete palette currently in use after resolving `ThemeMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeVariant {
    Dark,
    Light,
}

// 0 = Dark (Deep Ocean), 1 = Light (Morning Tide). GPUI renders on the main thread;
// palette reads are cheap and always reflect the latest switch.
static ACTIVE_VARIANT: AtomicU8 = AtomicU8::new(0);

pub fn resolve_variant(mode: ThemeMode, system_dark: bool) -> ThemeVariant {
    match mode {
        ThemeMode::System => {
            if system_dark {
                ThemeVariant::Dark
            } else {
                ThemeVariant::Light
            }
        }
        ThemeMode::Dark => ThemeVariant::Dark,
        ThemeMode::Light => ThemeVariant::Light,
    }
}

pub fn set_variant(variant: ThemeVariant) {
    ACTIVE_VARIANT.store(
        match variant {
            ThemeVariant::Dark => 0,
            ThemeVariant::Light => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn apply_mode(mode: ThemeMode, system_dark: bool) -> ThemeVariant {
    let variant = resolve_variant(mode, system_dark);
    set_variant(variant);
    variant
}

pub fn variant() -> ThemeVariant {
    if ACTIVE_VARIANT.load(Ordering::Relaxed) == 1 {
        ThemeVariant::Light
    } else {
        ThemeVariant::Dark
    }
}

pub fn is_light() -> bool {
    variant() == ThemeVariant::Light
}

struct Palette {
    bg: u32,
    sidebar: u32,
    surface: u32,
    surface2: u32,
    surface3: u32,
    surface_hover: u32,
    border: u32,
    border_hi: u32,
    overlay: u32,
    overlay_alpha: f32,
    code_bg: u32,
    code_text: u32,
    text: u32,
    muted: u32,
    faint: u32,
    dim: u32,
    accent: u32,
    accent_ink: u32,
    accent_hover: u32,
    accent_surface: u32,
    nav_active_bg: u32,
    nav_active_border: u32,
    hero_bg_start: u32,
    hero_bg_end: u32,
    hero_border: u32,
    brand_end: u32,
    brand_ink: u32,
    error_text: u32,
    blue: u32,
    purple: u32,
    amber: u32,
    red: u32,
    red_hover: u32,
    danger_ink: u32,
    green: u32,
    pink: u32,
    cyan: u32,
    orange: u32,
}

const DARK: Palette = Palette {
    bg: 0x0A0F16,
    sidebar: 0x0B1119,
    surface: 0x101822,
    surface2: 0x14202C,
    surface3: 0x1B2A3A,
    surface_hover: 0x182633,
    border: 0x1D2B3A,
    border_hi: 0x2C3F53,
    overlay: 0x05080D,
    overlay_alpha: 0.78,
    code_bg: 0x0A1119,
    code_text: 0xB8CADC,
    text: 0xE9EFF6,
    muted: 0x90A3B8,
    faint: 0x62768B,
    dim: 0x44566A,
    accent: 0x3DDCB4,
    accent_ink: 0x052019,
    accent_hover: 0x67ECCD,
    accent_surface: 0x11212B,
    nav_active_bg: 0x11262B,
    nav_active_border: 0x1D3B3D,
    hero_bg_start: 0x102B2E,
    hero_bg_end: 0x101C27,
    hero_border: 0x1B3B42,
    brand_end: 0x2BB8F0,
    brand_ink: 0x05201A,
    error_text: 0xFFB3B3,
    blue: 0x58A6FF,
    purple: 0xA78BFA,
    amber: 0xF5B74F,
    red: 0xFF6B6B,
    red_hover: 0xFF8585,
    danger_ink: 0x1D070A,
    green: 0x4ADE80,
    pink: 0xF472B6,
    cyan: 0x22D3EE,
    orange: 0xFB923C,
};

const LIGHT: Palette = Palette {
    bg: 0xF3F6FA,
    sidebar: 0xEBF0F6,
    surface: 0xFFFFFF,
    surface2: 0xF1F5F9,
    surface3: 0xE2E9F1,
    surface_hover: 0xEAF0F6,
    border: 0xD5DEE9,
    border_hi: 0xB6C4D4,
    overlay: 0x101828,
    overlay_alpha: 0.42,
    code_bg: 0xF4F7FA,
    code_text: 0x243B53,
    text: 0x101C2C,
    muted: 0x51647A,
    faint: 0x6F8298,
    dim: 0xA3B1C2,
    accent: 0x0D8A78,
    accent_ink: 0xFFFFFF,
    accent_hover: 0x0B7566,
    accent_surface: 0xE6F4F0,
    nav_active_bg: 0xE3F2EE,
    nav_active_border: 0xBFE0D8,
    hero_bg_start: 0xEAF6F3,
    hero_bg_end: 0xF7FAFC,
    hero_border: 0xCBE3DD,
    brand_end: 0x1E9BD7,
    brand_ink: 0xFFFFFF,
    error_text: 0xB42318,
    blue: 0x1D5FD0,
    purple: 0x6D3FD1,
    amber: 0xA15C07,
    red: 0xCF2F2F,
    red_hover: 0xB91C1C,
    danger_ink: 0xFFFFFF,
    green: 0x167A3D,
    pink: 0xBE2C77,
    cyan: 0x0E7C99,
    orange: 0xB45309,
};

fn palette() -> &'static Palette {
    match variant() {
        ThemeVariant::Dark => &DARK,
        ThemeVariant::Light => &LIGHT,
    }
}

// ── Surfaces ────────────────────────────────────────────────────────────────
pub fn bg() -> Rgba {
    rgb(palette().bg)
}
pub fn sidebar() -> Rgba {
    rgb(palette().sidebar)
}
pub fn surface() -> Rgba {
    rgb(palette().surface)
}
pub fn surface2() -> Rgba {
    rgb(palette().surface2)
}
pub fn surface3() -> Rgba {
    rgb(palette().surface3)
}
pub fn surface_hover() -> Rgba {
    rgb(palette().surface_hover)
}
pub fn border() -> Rgba {
    rgb(palette().border)
}
pub fn border_hi() -> Rgba {
    rgb(palette().border_hi)
}
pub fn overlay() -> Rgba {
    let p = palette();
    rgb(p.overlay).opacity(p.overlay_alpha)
}
pub fn code_bg() -> Rgba {
    rgb(palette().code_bg)
}
pub fn code_text() -> Rgba {
    rgb(palette().code_text)
}
pub fn accent_surface() -> Rgba {
    rgb(palette().accent_surface)
}
pub fn nav_active_bg() -> Rgba {
    rgb(palette().nav_active_bg)
}
pub fn nav_active_border() -> Rgba {
    rgb(palette().nav_active_border)
}
pub fn hero_bg_start() -> Rgba {
    rgb(palette().hero_bg_start)
}
pub fn hero_bg_end() -> Rgba {
    rgb(palette().hero_bg_end)
}
pub fn hero_border() -> Rgba {
    rgb(palette().hero_border)
}
pub fn brand_end() -> Rgba {
    rgb(palette().brand_end)
}
pub fn brand_ink() -> Rgba {
    rgb(palette().brand_ink)
}
pub fn error_text() -> Rgba {
    rgb(palette().error_text)
}

// ── Text ────────────────────────────────────────────────────────────────────
pub fn text() -> Rgba {
    rgb(palette().text)
}
pub fn muted() -> Rgba {
    rgb(palette().muted)
}
pub fn faint() -> Rgba {
    rgb(palette().faint)
}
pub fn dim() -> Rgba {
    rgb(palette().dim)
}

// ── Accents ─────────────────────────────────────────────────────────────────
pub fn accent() -> Rgba {
    rgb(palette().accent)
}
pub fn accent_soft() -> Rgba {
    accent().opacity(match variant() {
        ThemeVariant::Dark => 0.13,
        ThemeVariant::Light => 0.11,
    })
}
pub fn accent_soft_hi() -> Rgba {
    accent().opacity(match variant() {
        ThemeVariant::Dark => 0.22,
        ThemeVariant::Light => 0.20,
    })
}
pub fn accent_hover() -> Rgba {
    rgb(palette().accent_hover)
}
pub fn accent_ink() -> Rgba {
    rgb(palette().accent_ink)
}
pub fn blue() -> Rgba {
    rgb(palette().blue)
}
pub fn blue_soft() -> Rgba {
    blue().opacity(0.14)
}
pub fn purple() -> Rgba {
    rgb(palette().purple)
}
pub fn purple_soft() -> Rgba {
    purple().opacity(0.15)
}
pub fn amber() -> Rgba {
    rgb(palette().amber)
}
pub fn amber_soft() -> Rgba {
    amber().opacity(0.14)
}
pub fn red() -> Rgba {
    rgb(palette().red)
}
pub fn red_hover() -> Rgba {
    rgb(palette().red_hover)
}
pub fn red_soft() -> Rgba {
    red().opacity(0.14)
}
pub fn red_soft_hi() -> Rgba {
    red().opacity(if is_light() { 0.22 } else { 0.24 })
}
pub fn danger_ink() -> Rgba {
    rgb(palette().danger_ink)
}
pub fn green() -> Rgba {
    rgb(palette().green)
}
pub fn green_soft() -> Rgba {
    green().opacity(0.13)
}
pub fn pink() -> Rgba {
    rgb(palette().pink)
}
pub fn cyan() -> Rgba {
    rgb(palette().cyan)
}
pub fn orange() -> Rgba {
    rgb(palette().orange)
}

pub fn engine_color(kind: crate::backend::models::EngineKind) -> Rgba {
    match kind {
        crate::backend::models::EngineKind::Docker => blue(),
        crate::backend::models::EngineKind::Podman => purple(),
    }
}

pub fn grade_color(score: u32) -> Rgba {
    match score {
        90..=100 => accent(),
        75..=89 => cyan(),
        55..=74 => amber(),
        35..=54 => orange(),
        _ => red(),
    }
}

pub fn state_color(state: &str) -> Rgba {
    match state {
        "running" => green(),
        "exited" | "stopped" => faint(),
        "paused" => amber(),
        "created" => blue(),
        "restarting" | "dead" | "removing" => red(),
        _ => muted(),
    }
}

pub fn state_soft(state: &str) -> Rgba {
    state_color(state).opacity(0.14)
}

pub fn alpha(c: Rgba, a: f32) -> Rgba {
    c.opacity(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_mode_resolution() {
        assert_eq!(resolve_variant(ThemeMode::System, true), ThemeVariant::Dark);
        assert_eq!(
            resolve_variant(ThemeMode::System, false),
            ThemeVariant::Light
        );
        assert_eq!(resolve_variant(ThemeMode::Dark, false), ThemeVariant::Dark);
        assert_eq!(resolve_variant(ThemeMode::Light, true), ThemeVariant::Light);
    }
}
