use crate::app::*;
use crate::assets::icon;
use crate::backend::models::{Network, short_id};
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, div, px};

pub(crate) fn is_default_network(name: &str) -> bool {
    matches!(name, "bridge" | "host" | "none" | "podman")
}

impl Whaler {
    pub(crate) fn render_networks(&self, cx: &mut Context<Self>) -> AnyElement {
        let all = &self.snapshot.networks;
        let q = self.query.trim().to_lowercase();
        let filtered: Vec<&Network> = all
            .iter()
            .filter(|n| {
                if q.is_empty() {
                    return true;
                }
                let hay = format!(
                    "{} {} {} {} {} {}",
                    n.name,
                    n.id,
                    n.driver,
                    n.subnet,
                    n.gateway,
                    n.containers.join(" ")
                )
                .to_lowercase();
                q.split_whitespace().all(|t| hay.contains(t))
            })
            .collect();

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_size(px(12.5))
                    .text_color(theme::muted())
                    .child(format!("共 {} 个网络", all.len()))
                    .when(!q.is_empty(), |d| {
                        d.child(pill(
                            format!("筛选出 {} 个", filtered.len()),
                            theme::accent(),
                            theme::accent_soft(),
                        ))
                    }),
            )
            .child(self.render_search_box(cx));

        let content: AnyElement = if all.is_empty() {
            card()
                .flex()
                .flex_col()
                .items_center()
                .pb(px(12.))
                .child(empty_state(
                    "network",
                    theme::amber(),
                    "还没有网络",
                    "创建自定义网络可以让容器通过名称互相发现，并与默认桥接网络隔离",
                ))
                .child(
                    btn_primary("empty-new-network", Some("plus"), "新建网络")
                        .on_click(cx.listener(|this, _, _, cx| this.open_create_network_modal(cx))),
                )
                .into_any_element()
        } else if filtered.is_empty() {
            card()
                .child(empty_state(
                    "search",
                    theme::faint(),
                    "没有匹配的网络",
                    "尝试更换搜索关键字或清空筛选条件",
                ))
                .into_any_element()
        } else {
            let mut grid = div().grid().grid_cols(2).gap(px(12.)).w_full();
            for (i, n) in filtered.iter().enumerate() {
                let n = *n;
                let default_net = is_default_network(&n.name);
                let open_net = n.clone();
                let del_name = n.name.clone();
                let copy_subnet = if n.subnet.is_empty() {
                    n.id.clone()
                } else {
                    n.subnet.clone()
                };

                let mut meta = div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .flex_wrap()
                    .child(pill(
                        if n.driver.is_empty() {
                            "bridge".into()
                        } else {
                            n.driver.clone()
                        },
                        theme::amber(),
                        theme::amber_soft(),
                    ))
                    .child(pill(
                        if n.scope.is_empty() {
                            "local".into()
                        } else {
                            n.scope.clone()
                        },
                        theme::muted(),
                        theme::surface2(),
                    ));
                if n.internal {
                    meta = meta.child(pill_icon(
                        "lock",
                        "内部网络",
                        theme::purple(),
                        theme::purple_soft(),
                    ));
                }
                if n.ipv6 {
                    meta = meta.child(pill("IPv6", theme::blue(), theme::blue_soft()));
                }
                if default_net {
                    meta = meta.child(pill("内置", theme::faint(), theme::surface2()));
                }

                let mut conn = div().flex().items_center().gap(px(5.)).flex_wrap();
                if n.containers.is_empty() {
                    conn = conn.child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::faint())
                            .child("当前没有容器连接到此网络"),
                    );
                } else {
                    for c in n.containers.iter().take(4) {
                        conn = conn.child(pill(c.clone(), theme::accent(), theme::accent_soft()));
                    }
                    if n.containers.len() > 4 {
                        conn = conn.child(pill(
                            format!("+{}", n.containers.len() - 4),
                            theme::faint(),
                            theme::surface2(),
                        ));
                    }
                }

                grid = grid.child(
                    card_pad()
                        .id(format!("network-card-{i}"))
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .min_w(px(0.))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::surface2()).border_color(theme::border_hi()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_network_drawer(open_net.clone(), cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .flex_none()
                                        .size(px(38.))
                                        .rounded(px(10.))
                                        .bg(theme::amber_soft())
                                        .text_color(theme::amber())
                                        .child(icon("network").size(px(19.))),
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
                                                .text_size(px(14.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::text())
                                                .truncate()
                                                .child(n.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .font_family(theme::FONT_MONO)
                                                .text_size(px(10.5))
                                                .text_color(theme::faint())
                                                .child(format!(
                                                    "{} · 创建于 {}",
                                                    short_id(&n.id),
                                                    if n.created.is_empty() { "—" } else { &n.created }
                                                )),
                                        ),
                                )
                                .child(meta),
                        )
                        .child(
                            div()
                                .grid()
                                .grid_cols(2)
                                .gap(px(8.))
                                .w_full()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.))
                                        .p(px(9.))
                                        .rounded(px(9.))
                                        .bg(theme::code_bg())
                                        .border_1()
                                        .border_color(theme::border())
                                        .child(
                                            div()
                                                .text_size(px(9.5))
                                                .text_color(theme::faint())
                                                .child("子网 SUBNET"),
                                        )
                                        .child(
                                            div()
                                                .font_family(theme::FONT_MONO)
                                                .text_size(px(11.5))
                                                .text_color(theme::text().opacity(0.9))
                                                .truncate()
                                                .child(if n.subnet.is_empty() { "—".into() } else { n.subnet.clone() }),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.))
                                        .p(px(9.))
                                        .rounded(px(9.))
                                        .bg(theme::code_bg())
                                        .border_1()
                                        .border_color(theme::border())
                                        .child(
                                            div()
                                                .text_size(px(9.5))
                                                .text_color(theme::faint())
                                                .child("网关 GATEWAY"),
                                        )
                                        .child(
                                            div()
                                                .font_family(theme::FONT_MONO)
                                                .text_size(px(11.5))
                                                .text_color(theme::text().opacity(0.9))
                                                .truncate()
                                                .child(if n.gateway.is_empty() { "—".into() } else { n.gateway.clone() }),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::faint())
                                        .child("已连接容器"),
                                )
                                .child(conn),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .pt(px(2.))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(theme::faint())
                                        .child(if default_net { "引擎内置网络，建议保留" } else { "点击卡片查看完整 Inspect 信息" }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(2.))
                                        .child(
                                            icon_btn(format!("net-copy-{i}"), "copy", theme::faint(), theme::text())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.copy_text(copy_subnet.clone(), "网络子网", cx);
                                                })),
                                        )
                                        .when(!default_net, |d| {
                                            d.child(
                                                icon_btn(format!("net-delete-{i}"), "trash-2", theme::faint(), theme::red())
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        cx.stop_propagation();
                                                        let name = del_name.clone();
                                                        this.open_confirm(
                                                            ConfirmModal {
                                                                title: "删除网络".into(),
                                                                message: format!("确定要删除网络「{name}」吗？请确保没有容器仍连接到该网络，否则删除会失败。"),
                                                                confirm_label: "删除网络".into(),
                                                                danger: true,
                                                                action: ConfirmAction::RemoveNetwork { name },
                                                            },
                                                            cx,
                                                        );
                                                    })),
                                            )
                                        }),
                                ),
                        ),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .w_full()
                .child(grid)
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::faint())
                        .child("提示：bridge / host / none（以及 Podman 的 podman 网络）由引擎内置管理，通常不需要删除。"),
                )
                .into_any_element()
        };

        div()
            .id("networks-page")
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
                    .child(toolbar)
                    .child(content),
            )
            .into_any_element()
    }
}
