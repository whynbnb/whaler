use gpui::{Rgba, rgb};

pub const FONT_SANS: &str = "IBM Plex Sans";
pub const FONT_MONO: &str = "JetBrains Mono";

// ── Surfaces ────────────────────────────────────────────────────────────────
pub fn bg() -> Rgba {
    rgb(0x0A0F16)
}
pub fn sidebar() -> Rgba {
    rgb(0x0B1119)
}
pub fn surface() -> Rgba {
    rgb(0x101822)
}
pub fn surface2() -> Rgba {
    rgb(0x14202C)
}
pub fn surface3() -> Rgba {
    rgb(0x1B2A3A)
}
pub fn surface_hover() -> Rgba {
    rgb(0x182633)
}
pub fn border() -> Rgba {
    rgb(0x1D2B3A)
}
pub fn border_hi() -> Rgba {
    rgb(0x2C3F53)
}
pub fn overlay() -> Rgba {
    rgb(0x05080D).opacity(0.78)
}
pub fn code_bg() -> Rgba {
    rgb(0x0A1119)
}

// ── Text ────────────────────────────────────────────────────────────────────
pub fn text() -> Rgba {
    rgb(0xE9EFF6)
}
pub fn muted() -> Rgba {
    rgb(0x90A3B8)
}
pub fn faint() -> Rgba {
    rgb(0x62768B)
}
pub fn dim() -> Rgba {
    rgb(0x44566A)
}

// ── Accents ─────────────────────────────────────────────────────────────────
pub fn accent() -> Rgba {
    rgb(0x3DDCB4)
}
pub fn accent_soft() -> Rgba {
    rgb(0x3DDCB4).opacity(0.13)
}
pub fn accent_ink() -> Rgba {
    rgb(0x052019)
}
pub fn blue() -> Rgba {
    rgb(0x58A6FF)
}
pub fn blue_soft() -> Rgba {
    rgb(0x58A6FF).opacity(0.14)
}
pub fn purple() -> Rgba {
    rgb(0xA78BFA)
}
pub fn purple_soft() -> Rgba {
    rgb(0xA78BFA).opacity(0.15)
}
pub fn amber() -> Rgba {
    rgb(0xF5B74F)
}
pub fn amber_soft() -> Rgba {
    rgb(0xF5B74F).opacity(0.14)
}
pub fn red() -> Rgba {
    rgb(0xFF6B6B)
}
pub fn red_soft() -> Rgba {
    rgb(0xFF6B6B).opacity(0.14)
}
pub fn green() -> Rgba {
    rgb(0x4ADE80)
}
pub fn green_soft() -> Rgba {
    rgb(0x4ADE80).opacity(0.13)
}
pub fn pink() -> Rgba {
    rgb(0xF472B6)
}
pub fn cyan() -> Rgba {
    rgb(0x22D3EE)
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
