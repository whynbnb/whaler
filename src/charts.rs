use crate::theme;
use gpui::{
    AnyElement, BorderStyle, Bounds, PathBuilder, Rgba, canvas, div, fill, point, prelude::*, px,
    quad, size, transparent_black,
};

/// Smooth-ish dual-series resource chart (CPU % + memory bytes) drawn on a GPU canvas.
pub fn resource_chart(cpu: Vec<f32>, mem: Vec<u64>) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let left = 6.0;
            let right = 6.0;
            let top = 8.0;
            let bottom = 8.0;
            let plot_w = (w - left - right).max(1.0);
            let plot_h = (h - top - bottom).max(1.0);
            let ox = f32::from(bounds.origin.x);
            let oy = f32::from(bounds.origin.y);

            // horizontal grid lines
            for i in 0..4 {
                let y = oy + top + plot_h * (i as f32 / 3.0);
                let line = Bounds::new(point(px(ox + left), px(y)), size(px(plot_w), px(1.0)));
                window.paint_quad(fill(line, theme::border().opacity(0.55)));
            }

            let n = cpu.len().max(mem.len());
            if n == 0 {
                return;
            }
            let step = if n > 1 { plot_w / (n - 1) as f32 } else { 0.0 };
            let x_at = |i: usize| ox + left + step * i as f32;

            let max_cpu = cpu.iter().cloned().fold(0.0_f32, f32::max).max(10.0) * 1.15;
            let max_mem = mem.iter().copied().max().unwrap_or(0).max(1) as f32 * 1.12;

            let cpu_pts: Vec<(f32, f32)> = cpu
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let y = oy + top + plot_h * (1.0 - (v / max_cpu).clamp(0.0, 1.0));
                    (x_at(i), y)
                })
                .collect();
            let mem_pts: Vec<(f32, f32)> = mem
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let y = oy + top + plot_h * (1.0 - (*v as f32 / max_mem).clamp(0.0, 1.0));
                    (x_at(i), y)
                })
                .collect();
            let base_y = oy + top + plot_h;

            // CPU area
            if cpu_pts.len() >= 2 {
                let mut b = PathBuilder::fill();
                b.move_to(point(px(cpu_pts[0].0), px(base_y)));
                for (x, y) in &cpu_pts {
                    b.line_to(point(px(*x), px(*y)));
                }
                b.line_to(point(px(cpu_pts[cpu_pts.len() - 1].0), px(base_y)));
                b.close();
                if let Ok(path) = b.build() {
                    window.paint_path(path, theme::accent().opacity(0.11));
                }
            }
            // Mem area (very subtle)
            if mem_pts.len() >= 2 {
                let mut b = PathBuilder::fill();
                b.move_to(point(px(mem_pts[0].0), px(base_y)));
                for (x, y) in &mem_pts {
                    b.line_to(point(px(*x), px(*y)));
                }
                b.line_to(point(px(mem_pts[mem_pts.len() - 1].0), px(base_y)));
                b.close();
                if let Ok(path) = b.build() {
                    window.paint_path(path, theme::blue().opacity(0.07));
                }
            }
            // Series strokes
            if mem_pts.len() >= 2 {
                let mut b = PathBuilder::stroke(px(1.8));
                b.move_to(point(px(mem_pts[0].0), px(mem_pts[0].1)));
                for (x, y) in mem_pts.iter().skip(1) {
                    b.line_to(point(px(*x), px(*y)));
                }
                if let Ok(path) = b.build() {
                    window.paint_path(path, theme::blue());
                }
            }
            if cpu_pts.len() >= 2 {
                let mut b = PathBuilder::stroke(px(2.0));
                b.move_to(point(px(cpu_pts[0].0), px(cpu_pts[0].1)));
                for (x, y) in cpu_pts.iter().skip(1) {
                    b.line_to(point(px(*x), px(*y)));
                }
                if let Ok(path) = b.build() {
                    window.paint_path(path, theme::accent());
                }
            }
            // Latest point markers
            if let Some(&(x, y)) = mem_pts.last() {
                window.paint_quad(quad(
                    Bounds::new(point(px(x - 3.0), px(y - 3.0)), size(px(6.0), px(6.0))),
                    px(3.0),
                    theme::blue(),
                    px(0.0),
                    transparent_black(),
                    BorderStyle::Solid,
                ));
            }
            if let Some(&(x, y)) = cpu_pts.last() {
                window.paint_quad(quad(
                    Bounds::new(point(px(x - 3.5), px(y - 3.5)), size(px(7.0), px(7.0))),
                    px(3.5),
                    theme::accent(),
                    px(0.0),
                    transparent_black(),
                    BorderStyle::Solid,
                ));
            }
        },
    )
    .size_full()
    .into_any_element()
}

/// Circular progress ring used by the security score card.
pub fn score_ring(score: u32, color: Rgba) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) / 2.0;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) / 2.0;
            let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0 - 8.0;
            let stroke = 10.0_f32;

            let build_arc = |frac: f32| -> Option<gpui::Path> {
                let steps = ((frac * 96.0).ceil() as usize).max(2);
                let start = -std::f32::consts::FRAC_PI_2;
                let sweep = frac * std::f32::consts::TAU;
                let mut b = PathBuilder::stroke(px(stroke));
                for i in 0..=steps {
                    let a = start + sweep * (i as f32 / steps as f32);
                    let x = cx + radius * a.cos();
                    let y = cy + radius * a.sin();
                    if i == 0 {
                        b.move_to(point(px(x), px(y)));
                    } else {
                        b.line_to(point(px(x), px(y)));
                    }
                }
                b.build().ok()
            };

            // Track
            let mut track = PathBuilder::stroke(px(stroke));
            for i in 0..=96 {
                let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * (i as f32 / 96.0);
                let x = cx + radius * a.cos();
                let y = cy + radius * a.sin();
                if i == 0 {
                    track.move_to(point(px(x), px(y)));
                } else {
                    track.line_to(point(px(x), px(y)));
                }
            }
            if let Ok(path) = track.build() {
                window.paint_path(path, theme::border_hi().opacity(0.65));
            }

            let frac = (score as f32 / 100.0).clamp(0.0, 1.0);
            if frac > 0.005 {
                if let Some(path) = build_arc(frac) {
                    window.paint_path(path, color);
                }
            }
            // Tick at the end of progress
            let a = -std::f32::consts::FRAC_PI_2 + frac * std::f32::consts::TAU;
            let x = cx + radius * a.cos();
            let y = cy + radius * a.sin();
            window.paint_quad(quad(
                Bounds::new(point(px(x - 4.0), px(y - 4.0)), size(px(8.0), px(8.0))),
                px(4.0),
                color,
                px(0.0),
                transparent_black(),
                BorderStyle::Solid,
            ));
        },
    )
    .absolute()
    .inset_0()
    .size_full()
    .into_any_element()
}

/// Small inline sparkline for stat cards (no axes).
pub fn sparkline(values: Vec<f32>, color: Rgba) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if values.len() < 2 || w <= 0.0 || h <= 0.0 {
                return;
            }
            let ox = f32::from(bounds.origin.x);
            let oy = f32::from(bounds.origin.y);
            let max = values.iter().cloned().fold(0.0_f32, f32::max).max(0.0001);
            let min = values.iter().cloned().fold(f32::MAX, f32::min).min(max);
            let range = (max - min).max(0.0001);
            let step = w / (values.len() - 1) as f32;
            let mut b = PathBuilder::stroke(px(1.6));
            for (i, v) in values.iter().enumerate() {
                let x = ox + step * i as f32;
                let y = oy + h - 2.0 - (h - 4.0) * ((v - min) / range);
                if i == 0 {
                    b.move_to(point(px(x), px(y)));
                } else {
                    b.line_to(point(px(x), px(y)));
                }
            }
            if let Ok(path) = b.build() {
                window.paint_path(path, color);
            }
        },
    )
    .w_full()
    .h(px(28.))
    .into_any_element()
}

pub fn vline() -> AnyElement {
    div()
        .w(px(1.))
        .h_full()
        .bg(theme::border())
        .into_any_element()
}
