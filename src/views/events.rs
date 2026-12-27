use crate::app::*;
use crate::assets::icon;
use crate::backend::models::short_id;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::views::dashboard::{event_action_color, short_action};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Rgba, div, px};

fn event_type_icon(type_: &str) -> &'static str {
    match type_.to_ascii_lowercase().as_str() {
        "container" => "container",
        "image" => "layers",
        "network" => "network",
        "volume" => "database",
        "pod" => "component",
        _ => "activity",
    }
}

fn event_type_color(type_: &str) -> Rgba {
    match type_.to_ascii_lowercase().as_str() {
        "container" => theme::accent(),
        "image" => theme::blue(),
        "network" => theme::amber(),
        "volume" => theme::purple(),
        "pod" => theme::purple(),
        _ => theme::muted(),
    }
}

fn ev_chip(
    id: &'static str,
    label: &'static str,
    count: usize,
    active: bool,
    color: Rgba,
) -> gpui::Stateful<Div> {
    let mut b = div()
        .id(id)
        .flex()
        .items_center()
        .flex_none()
        .gap(px(6.))
        .h(px(32.))
        .px(px(11.))
        .rounded(px(8.))
        .cursor_pointer()
        .border_1()
        .font_family(theme::FONT_SANS)
        .text_size(px(12.))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        });
    if active {
        b = b
            .bg(theme::surface3())
            .text_color(theme::text())
            .border_color(theme::border_hi());
    } else {
        b = b
            .text_color(theme::muted())
            .border_color(gpui::transparent_black())
            .hover(|s| s.bg(theme::surface()).text_color(theme::text()));
    }
    b.child(label).child(
        div()
            .text_size(px(10.5))
            .font_family(theme::FONT_MONO)
            .text_color(if active { color } else { theme::faint() })
            .child(count.to_string()),
    )
}

impl Whaler {
    pub(crate) fn render_events(&self, cx: &mut Context<Self>) -> AnyElement {
        let following = self.events_following;
        let kind = self
            .config
            .active()
            .map(|p| p.kind)
            .unwrap_or(crate::backend::models::EngineKind::Docker);
        let filtered: Vec<&crate::backend::models::EventItem> = self
            .events
            .iter()
            .filter(|e| self.events_filter.matches(e))
            .collect();

        // Header card
        let header = card_pad()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .flex_wrap()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(11.))
                            .min_w(px(0.))
                            .child(
                                div()
                                    .relative()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_none()
                                    .size(px(38.))
                                    .rounded(px(11.))
                                    .bg(if following { theme::green_soft() } else { theme::surface2() })
                                    .text_color(if following { theme::green() } else { theme::faint() })
                                    .child(icon("activity").size(px(19.))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.))
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.))
                                            .flex_wrap()
                                            .child(
                                                div()
                                                    .text_size(px(14.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme::text())
                                                    .child(t("引擎事件流")),
                                            )
                                            .child(pill_icon(
                                                if following { "wifi" } else { "circle-stop" },
                                                if following { t("监听中") } else { t("已暂停") },
                                                if following { theme::green() } else { theme::faint() },
                                                if following { theme::green_soft() } else { theme::surface2() },
                                            ))
                                            .child(pill(
                                                format!("{} events", kind.display().to_lowercase()),
                                                theme::muted(),
                                                theme::surface2(),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(theme::muted())
                                            .child(if following {
                                                t("正在监听引擎事件，新事件实时追加到时间线；容器数据面板会按刷新间隔同步")
                                            } else {
                                                t("事件流已暂停，历史事件仍可查看；点击「恢复实时」重新连接并加载最近 2 小时事件")
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .child(
                                if following {
                                    btn_secondary_sm("events-toggle", Some("square"), t("暂停实时"))
                                } else {
                                    btn_primary_sm("events-toggle", Some("play"), t("恢复实时"))
                                }
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_events_follow(cx))),
                            )
                            .child(
                                btn_secondary_sm("events-reload", Some("rotate-cw"), t("重新加载")).on_click(
                                    cx.listener(|this, _, _, cx| this.start_events(true, cx)),
                                ),
                            )
                            .child(
                                btn_ghost_sm("events-clear", Some("trash-2"), t("清空列表")).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.events.clear();
                                        cx.notify();
                                    }),
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .flex_wrap()
                    .child(
                        ev_chip("ev-filter-all", t("全部"), self.events.len(), self.events_filter == EventsFilter::All, theme::text())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.events_filter = EventsFilter::All;
                                cx.notify();
                            })),
                    )
                    .child(
                        ev_chip("ev-filter-container", t("容器"), self.events_counts(EventsFilter::Container), self.events_filter == EventsFilter::Container, theme::green())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.events_filter = EventsFilter::Container;
                                cx.notify();
                            })),
                    )
                    .child(
                        ev_chip("ev-filter-image", t("镜像"), self.events_counts(EventsFilter::Image), self.events_filter == EventsFilter::Image, theme::blue())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.events_filter = EventsFilter::Image;
                                cx.notify();
                            })),
                    )
                    .child(
                        ev_chip("ev-filter-network", t("网络"), self.events_counts(EventsFilter::Network), self.events_filter == EventsFilter::Network, theme::amber())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.events_filter = EventsFilter::Network;
                                cx.notify();
                            })),
                    )
                    .child(
                        ev_chip("ev-filter-volume", t("数据卷"), self.events_counts(EventsFilter::Volume), self.events_filter == EventsFilter::Volume, theme::purple())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.events_filter = EventsFilter::Volume;
                                cx.notify();
                            })),
                    )
                    .child(
                        ev_chip("ev-filter-other", t("其他"), self.events_counts(EventsFilter::Other), self.events_filter == EventsFilter::Other, theme::muted())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.events_filter = EventsFilter::Other;
                                cx.notify();
                            })),
                    ),
            );

        // Timeline card
        let mut list = card().flex().flex_col().w_full().overflow_hidden();
        if filtered.is_empty() {
            let empty_title = if self.events.is_empty() && following {
                t("正在等待事件…")
            } else if self.events.is_empty() {
                t("事件流已暂停")
            } else {
                t("当前筛选下没有事件")
            };
            let empty_desc = if self.events.is_empty() && following {
                t("启动、停止一个容器，或拉取、删除一个镜像，事件会实时出现在这里")
            } else if self.events.is_empty() {
                t("恢复实时事件流后，会重新加载最近 2 小时的历史事件并持续监听")
            } else {
                t("切换到「全部」查看其他类型的事件")
            };
            let mut box_el = empty_state("activity", theme::faint(), empty_title, empty_desc);
            if self.events.is_empty() && !following {
                box_el = div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pb(px(12.))
                    .child(box_el)
                    .child(
                        btn_primary("events-empty-resume", Some("play"), t("恢复实时"))
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_events_follow(cx))),
                    );
            }
            list = list.child(box_el);
        } else {
            for (i, ev) in filtered.iter().enumerate() {
                let action_color = event_action_color(&ev.action);
                let type_color = event_type_color(&ev.type_);
                let clickable = ev.type_.eq_ignore_ascii_case("container")
                    && self.snapshot.container(&ev.actor_id).is_some();
                let open_id = ev.actor_id.clone();
                let meta_line = if !ev.image.is_empty() {
                    ev.image.clone()
                } else if !ev.attributes.is_empty() {
                    let attrs: Vec<String> = ev
                        .attributes
                        .iter()
                        .filter(|(k, _)| {
                            !matches!(
                                k.as_str(),
                                "name"
                                    | "image"
                                    | "com.docker.compose.project"
                                    | "com.docker.compose.service"
                            )
                        })
                        .take(2)
                        .map(|(k, v)| format!("{k}={v}"))
                        .collect();
                    if attrs.is_empty() {
                        format!("{} {}", ev.type_, short_id(&ev.actor_id))
                    } else {
                        attrs.join(" · ")
                    }
                } else {
                    format!("{} {}", ev.type_, short_id(&ev.actor_id))
                };
                let row = div()
                    .id(format!("event-row-{i}"))
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .min_h(px(58.))
                    .px(px(16.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(theme::border().opacity(0.55))
                    .when(clickable, |d| {
                        d.cursor_pointer()
                            .hover(|s| s.bg(theme::surface_hover()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_container(open_id.clone(), ContainerTab::Overview, cx);
                            }))
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .size(px(34.))
                            .rounded(px(9.))
                            .bg(type_color.opacity(0.12))
                            .text_color(type_color)
                            .child(icon(event_type_icon(&ev.type_)).size(px(17.))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .w(px(92.))
                            .h(px(24.))
                            .rounded(px(7.))
                            .bg(action_color.opacity(0.13))
                            .text_color(action_color)
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .child(truncate_mid(&short_action(&ev.action), 12)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.))
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .min_w(px(0.))
                                            .truncate()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .child(if ev.name.is_empty() {
                                                short_id(&ev.actor_id)
                                            } else {
                                                ev.name.clone()
                                            }),
                                    )
                                    .child(pill(
                                        ev.type_.to_ascii_lowercase(),
                                        type_color,
                                        type_color.opacity(0.11),
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::faint())
                                    .truncate()
                                    .child(meta_line),
                            ),
                    )
                    .when(clickable, |d| {
                        d.child(
                            icon("chevron-right")
                                .size(px(15.))
                                .text_color(theme::faint()),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .flex_none()
                            .gap(px(2.))
                            .child(
                                div()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(11.))
                                    .text_color(theme::muted())
                                    .child(ev.timestamp_text()),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_family(theme::FONT_MONO)
                                    .text_color(theme::dim())
                                    .child(short_id(&ev.actor_id)),
                            ),
                    );
                list = list.child(row);
            }
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(16.))
                    .py(px(11.))
                    .text_size(px(11.))
                    .text_color(theme::faint())
                    .child(tf!(
                        "显示 {} 条 · 内存中保留 {} 条（最多 500 条）",
                        filtered.len(),
                        self.events.len()
                    ))
                    .child(t("点击容器事件可跳转到对应容器详情")),
            );
        }

        div()
            .id("events-page")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .p(px(26.))
                    .pb(px(32.))
                    .w_full()
                    .child(header)
                    .child(list),
            )
            .into_any_element()
    }
}

fn truncate_mid(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let out: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{out}…")
    }
}
