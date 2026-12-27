use crate::assets::icon;
use crate::backend::models::EngineKind;
use crate::input::TextInput;
use crate::theme;
use gpui::{
    AnyElement, Div, ElementId, Entity, FontWeight, ObjectFit, Rgba, SharedString, Stateful, div,
    img, prelude::*, px,
};

pub fn brand_mark(size: f32) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(px(size))
        .child(
            img(crate::assets::APP_ICON_ASSET)
                .size(px(size))
                .object_fit(ObjectFit::Contain),
        )
}

pub fn kind_tile(kind: EngineKind, size: f32) -> Div {
    let color = if kind == EngineKind::Docker {
        theme::blue()
    } else {
        theme::purple()
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(px(size))
        .rounded(px(size * 0.28))
        .bg(color.opacity(0.14))
        .text_color(color)
        .child(
            icon(if kind == EngineKind::Docker {
                "container"
            } else {
                "component"
            })
            .size(px(size * 0.55))
            .text_color(color),
        )
}

pub fn card() -> Div {
    div()
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .rounded(px(14.))
}

pub fn card_pad() -> Div {
    card().p(px(18.))
}

pub fn ui_text(size: f32, color: Rgba) -> Div {
    div()
        .text_size(px(size))
        .text_color(color)
        .font_family(theme::FONT_SANS)
}

pub fn section_label(label: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::faint())
        .font_family(theme::FONT_SANS)
        .child(label.into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Soft,
    Danger,
    DangerGhost,
}

pub fn make_btn(
    id: impl Into<ElementId>,
    kind: BtnKind,
    small: bool,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let height = if small { 28.0 } else { 34.0 };
    let px_x = if small { 10.0 } else { 13.0 };
    let text_size = if small { 12.0 } else { 12.5 };
    let mut b = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .gap(px(6.))
        .h(px(height))
        .px(px(px_x))
        .rounded(px(if small { 8.0 } else { 9.0 }))
        .font_family(theme::FONT_SANS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(text_size))
        .cursor_pointer()
        .active(|s| s.opacity(0.82));
    b = match kind {
        BtnKind::Primary => b
            .bg(theme::accent())
            .text_color(theme::accent_ink())
            .hover(|s| s.bg(theme::accent_hover())),
        BtnKind::Secondary => b
            .bg(theme::surface2())
            .text_color(theme::text())
            .border_1()
            .border_color(theme::border())
            .hover(|s| s.bg(theme::surface3()).border_color(theme::border_hi())),
        BtnKind::Ghost => b
            .bg(gpui::transparent_black())
            .text_color(theme::muted())
            .hover(|s| s.bg(theme::surface2()).text_color(theme::text())),
        BtnKind::Soft => b
            .bg(theme::accent_soft())
            .text_color(theme::accent())
            .hover(|s| s.bg(theme::accent_soft_hi())),
        BtnKind::Danger => b
            .bg(theme::red())
            .text_color(theme::danger_ink())
            .hover(|s| s.bg(theme::red_hover())),
        BtnKind::DangerGhost => b
            .bg(theme::red_soft())
            .text_color(theme::red())
            .hover(|s| s.bg(theme::red_soft_hi())),
    };
    if let Some(name) = icon_name {
        let fg = match kind {
            BtnKind::Primary => theme::accent_ink(),
            BtnKind::Secondary => theme::text(),
            BtnKind::Ghost => theme::muted(),
            BtnKind::Soft => theme::accent(),
            BtnKind::Danger => theme::danger_ink(),
            BtnKind::DangerGhost => theme::red(),
        };
        b = b.child(
            icon(name)
                .size(px(if small { 13.5 } else { 15. }))
                .text_color(fg),
        );
    }
    b.child(label)
}

pub fn btn_primary(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Primary, false, icon_name, label)
}

pub fn btn_primary_sm(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Primary, true, icon_name, label)
}

pub fn btn_secondary(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Secondary, false, icon_name, label)
}

pub fn btn_secondary_icon(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Secondary, false, icon_name, label)
}

pub fn btn_secondary_sm(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Secondary, true, icon_name, label)
}

pub fn btn_ghost(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Ghost, false, icon_name, label)
}

pub fn btn_ghost_sm(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Ghost, true, icon_name, label)
}

pub fn btn_soft_sm(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Soft, true, icon_name, label)
}

pub fn btn_danger(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Danger, false, icon_name, label)
}

pub fn btn_danger_sm(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::Danger, true, icon_name, label)
}

pub fn btn_danger_ghost(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::DangerGhost, false, icon_name, label)
}

pub fn btn_danger_ghost_sm(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    make_btn(id, BtnKind::DangerGhost, true, icon_name, label)
}

/// Small square icon-only button. The icon inherits the button's text color.
pub fn icon_btn(
    id: impl Into<ElementId>,
    icon_name: &'static str,
    color: Rgba,
    hover_color: Rgba,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(px(28.))
        .rounded(px(7.))
        .cursor_pointer()
        .text_color(color)
        .hover(move |s| s.bg(theme::surface3()).text_color(hover_color))
        .child(icon(icon_name).size(px(15.5)).text_color(color))
}

pub fn icon_btn_disabled(id: impl Into<ElementId>, icon_name: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(px(28.))
        .rounded(px(7.))
        .text_color(theme::dim().opacity(0.55))
        .child(
            icon(icon_name)
                .size(px(15.5))
                .text_color(theme::dim().opacity(0.55)),
        )
}

pub fn pill(label: impl Into<SharedString>, fg: Rgba, bg: Rgba) -> Div {
    div()
        .flex()
        .items_center()
        .flex_none()
        .gap(px(4.))
        .h(px(21.))
        .px(px(8.))
        .rounded(px(999.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .font_family(theme::FONT_SANS)
        .child(label.into())
}

pub fn pill_icon(
    icon_name: &'static str,
    label: impl Into<SharedString>,
    fg: Rgba,
    bg: Rgba,
) -> Div {
    pill(label, fg, bg)
        .gap(px(4.))
        .child(icon(icon_name).size(px(11.5)).text_color(fg))
}

pub fn state_pill(state: &str, label: &str) -> Div {
    div()
        .flex()
        .items_center()
        .flex_none()
        .gap(px(6.))
        .h(px(23.))
        .px(px(9.))
        .rounded(px(999.))
        .bg(theme::state_soft(state))
        .text_color(theme::state_color(state))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .font_family(theme::FONT_SANS)
        .child(
            div()
                .size(px(6.))
                .rounded_full()
                .bg(theme::state_color(state)),
        )
        .child(label.to_string())
}

pub fn dot(color: Rgba, size: f32) -> Div {
    div().flex_none().size(px(size)).rounded_full().bg(color)
}

pub fn checkbox(id: impl Into<ElementId>, checked: bool) -> Stateful<Div> {
    let mut b = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(px(17.))
        .rounded(px(5.))
        .cursor_pointer();
    if checked {
        b = b
            .bg(theme::accent())
            .border_1()
            .border_color(theme::accent())
            .text_color(theme::accent_ink())
            .child(icon("check").size(px(12.)).text_color(theme::accent_ink()));
    } else {
        b = b
            .bg(theme::surface2())
            .border_1()
            .border_color(theme::border_hi())
            .hover(|s| s.border_color(theme::accent()));
    }
    b
}

pub fn toggle(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    let mut b = div()
        .id(id)
        .flex()
        .items_center()
        .flex_none()
        .w(px(34.))
        .h(px(20.))
        .p(px(3.))
        .rounded_full()
        .cursor_pointer()
        .bg(if on {
            theme::accent()
        } else {
            theme::surface3()
        })
        .when(on, |d| d.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(if on {
            theme::accent_ink()
        } else {
            theme::muted()
        }));
    b = b.hover(|s| s.opacity(0.9));
    b
}

pub fn input_box(input: &Entity<TextInput>, mono: bool, height: f32) -> Div {
    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(height))
        .px(px(11.))
        .rounded(px(9.))
        .bg(theme::surface2())
        .border_1()
        .border_color(theme::border())
        .text_color(theme::text())
        .font_family(if mono {
            theme::FONT_MONO
        } else {
            theme::FONT_SANS
        })
        .text_size(px(if mono { 12. } else { 13. }))
        .hover(|s| s.border_color(theme::border_hi()))
        .child(input.clone())
}

/// Scrollable multi-line code editor surface for YAML / JSON-style input.
pub fn textarea_box(input: &Entity<TextInput>, height: f32) -> gpui::Stateful<Div> {
    div()
        .id("whaler-textarea")
        .w_full()
        .h(px(height))
        .overflow_y_scroll()
        .px(px(12.))
        .py(px(9.))
        .rounded(px(9.))
        .bg(theme::surface2())
        .border_1()
        .border_color(theme::border())
        .text_color(theme::text())
        .font_family(theme::FONT_MONO)
        .text_size(px(12.))
        .line_height(px(18.))
        .hover(|s| s.border_color(theme::border_hi()))
        .child(input.clone())
}

pub fn labeled_field(
    label: impl Into<SharedString>,
    required: bool,
    hint: Option<&'static str>,
    control: impl IntoElement,
) -> Div {
    let label: SharedString = label.into();
    let mut head = div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::muted())
                .font_family(theme::FONT_SANS)
                .child(label)
                .when(required, |d| {
                    d.child(div().text_color(theme::amber()).child("*"))
                }),
        );
    if let Some(h) = hint {
        head = head.child(
            div()
                .text_size(px(10.5))
                .text_color(theme::faint())
                .font_family(theme::FONT_SANS)
                .child(h),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .w_full()
        .child(head)
        .child(control)
}

pub fn info_row(label: impl Into<SharedString>, value: impl Into<SharedString>, mono: bool) -> Div {
    let label: SharedString = label.into();
    let value: SharedString = value.into();
    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .w_full()
        .py(px(6.))
        .child(
            div()
                .flex_none()
                .w(px(92.))
                .text_size(px(11.5))
                .text_color(theme::faint())
                .font_family(theme::FONT_SANS)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(if mono { 11.5 } else { 12.5 }))
                .text_color(theme::text())
                .font_family(if mono {
                    theme::FONT_MONO
                } else {
                    theme::FONT_SANS
                })
                .child(value),
        )
}

pub fn divider() -> Div {
    div().w_full().h(px(1.)).bg(theme::border())
}

pub fn kbd(label: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(20.))
        .px(px(6.))
        .rounded(px(5.))
        .bg(theme::surface2())
        .border_1()
        .border_color(theme::border())
        .text_color(theme::muted())
        .text_size(px(10.))
        .font_family(theme::FONT_MONO)
        .child(label.into())
}

pub fn empty_state(
    icon_name: &'static str,
    icon_color: Rgba,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .py(px(52.))
        .px(px(24.))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(58.))
                .rounded(px(18.))
                .bg(icon_color.opacity(0.12))
                .text_color(icon_color)
                .mb(px(4.))
                .child(icon(icon_name).size(px(28.)).text_color(icon_color)),
        )
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text())
                .font_family(theme::FONT_SANS)
                .child(title.into()),
        )
        .child(
            div()
                .max_w(px(430.))
                .text_size(px(12.5))
                .text_color(theme::muted())
                .font_family(theme::FONT_SANS)
                .text_center()
                .child(description.into()),
        )
}

pub fn code_block(text: impl Into<SharedString>, text_size: f32) -> Div {
    div()
        .w_full()
        .p(px(13.))
        .rounded(px(10.))
        .bg(theme::code_bg())
        .border_1()
        .border_color(theme::border())
        .font_family(theme::FONT_MONO)
        .text_size(px(text_size))
        .line_height(px(text_size * 1.55))
        .text_color(theme::code_text())
        .child(text.into())
}

pub fn skeleton_block(w: f32, h: f32) -> Div {
    div()
        .w(px(w))
        .h(px(h))
        .rounded(px(8.))
        .bg(theme::surface2())
}

pub fn spacer() -> AnyElement {
    div().flex_1().into_any_element()
}

pub fn vspace(h: f32) -> AnyElement {
    div().w_full().h(px(h)).into_any_element()
}

pub fn hspace(w: f32) -> AnyElement {
    div().flex_none().w(px(w)).into_any_element()
}

pub fn truncate_text(text: impl Into<SharedString>) -> Div {
    div().min_w(px(0.)).truncate().child(text.into())
}

pub fn mono(text: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    div()
        .font_family(theme::FONT_MONO)
        .text_size(px(size))
        .text_color(color)
        .child(text.into())
}

/// Two-column key/value row that wraps gracefully for long keys and values.
pub fn kv_row(key: &str, value: &str, key_w: f32) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .w_full()
        .py(px(4.))
        .child(
            div()
                .flex_none()
                .w(px(key_w))
                .font_family(theme::FONT_MONO)
                .text_size(px(10.5))
                .line_height(px(16.))
                .text_color(theme::blue().opacity(0.9))
                .child(key.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(11.5))
                .line_height(px(17.))
                .text_color(theme::text().opacity(0.86))
                .child(if value.is_empty() {
                    "—".to_string()
                } else {
                    value.to_string()
                }),
        )
}
