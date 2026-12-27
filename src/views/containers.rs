use crate::app::*;
use crate::assets::icon;
use crate::backend::models::*;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Rgba, div, px};

fn th(label: &'static str) -> Div {
    div()
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::faint())
        .font_family(theme::FONT_SANS)
        .child(label)
}

fn ports_compact(c: &Container) -> String {
    let mut seen: Vec<String> = vec![];
    for p in c.ports.iter().filter(|p| p.public()) {
        let s = p.short();
        if !seen.contains(&s) {
            seen.push(s);
        }
    }
    if seen.is_empty() {
        for p in &c.ports {
            let s = p.short();
            if !seen.contains(&s) {
                seen.push(s);
            }
        }
    }
    if seen.is_empty() {
        return "—".into();
    }
    let extra = seen.len().saturating_sub(2);
    let mut out = seen.into_iter().take(2).collect::<Vec<_>>().join(", ");
    if extra > 0 {
        out.push_str(&format!(" +{extra}"));
    }
    out
}

fn filter_chip(
    id: String,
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
        .h(px(34.))
        .px(px(12.))
        .rounded(px(9.))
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
            .bg(gpui::transparent_black())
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
    pub(crate) fn render_containers(&self, cx: &mut Context<Self>) -> AnyElement {
        let sn = &self.snapshot;
        let all = &sn.containers;
        let running = all.iter().filter(|c| c.is_running()).count();
        let stopped = all
            .iter()
            .filter(|c| matches!(c.state.as_str(), "exited" | "created"))
            .count();
        let issues = all
            .iter()
            .filter(|c| ContainerFilter::Issues.matches(c))
            .count();
        let q = self.query.trim().to_lowercase();
        let filtered: Vec<&Container> = all
            .iter()
            .filter(|c| self.container_filter.matches(c))
            .filter(|c| crate::actions::container_matches(c, &q))
            .collect();
        let visible_ids: Vec<String> = filtered.iter().map(|c| c.id.clone()).collect();
        let selected_visible = visible_ids
            .iter()
            .filter(|id| self.selected_containers.contains(*id))
            .count();
        let all_selected = !visible_ids.is_empty() && selected_visible == visible_ids.len();
        let sel_ids: Vec<String> = all
            .iter()
            .filter(|c| self.selected_containers.contains(&c.id))
            .map(|c| c.id.clone())
            .collect();

        // ── Toolbar ──
        let filters = [
            (ContainerFilter::All, t("全部"), all.len(), theme::text()),
            (
                ContainerFilter::Running,
                t("运行中"),
                running,
                theme::green(),
            ),
            (
                ContainerFilter::Stopped,
                t("已停止"),
                stopped,
                theme::faint(),
            ),
            (ContainerFilter::Issues, t("需关注"), issues, theme::amber()),
        ];
        let mut chips = div().flex().items_center().gap(px(4.));
        for (f, label, count, color) in filters {
            let active = self.container_filter == f;
            chips = chips.child(
                filter_chip(
                    format!("container-filter-{}", f.label()),
                    label,
                    count,
                    active,
                    color,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.container_filter = f;
                    this.selected_containers.clear();
                    cx.notify();
                })),
            );
        }
        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .w_full()
            .child(chips)
            .child(self.render_search_box(cx));

        // ── Bulk bar ──
        let bulk_bar: Option<AnyElement> = if sel_ids.is_empty() {
            None
        } else {
            let ids_start = sel_ids.clone();
            let ids_stop = sel_ids.clone();
            let ids_restart = sel_ids.clone();
            Some(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .w_full()
                    .px(px(14.))
                    .py(px(9.))
                    .rounded(px(12.))
                    .bg(theme::nav_active_bg())
                    .border_1()
                    .border_color(theme::nav_active_border())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.))
                            .text_color(theme::accent())
                            .child(icon("check").size(px(15.)))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(tf!("已选择 {} 个容器", sel_ids.len())),
                            )
                            .child(btn_ghost_sm("bulk-clear", None, t("取消选择")).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.selected_containers.clear();
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .child(btn_soft_sm("bulk-start", Some("play"), t("启动")).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.do_bulk_action(ids_start.clone(), "start", false, cx);
                                }),
                            ))
                            .child(
                                btn_secondary_sm("bulk-stop", Some("square"), t("停止")).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.do_bulk_action(ids_stop.clone(), "stop", false, cx);
                                    }),
                                ),
                            )
                            .child(
                                btn_secondary_sm("bulk-restart", Some("rotate-cw"), t("重启"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.do_bulk_action(
                                            ids_restart.clone(),
                                            "restart",
                                            false,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                btn_danger_ghost_sm("bulk-delete", Some("trash-2"), t("删除"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.ask_remove_selected(cx)),
                                    ),
                            ),
                    )
                    .into_any_element(),
            )
        };

        // ── Table ──
        let mut table = card().flex().flex_col().w_full().overflow_hidden();
        if all.is_empty() {
            table = table.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pb(px(12.))
                    .child(empty_state(
                        "container",
                        theme::blue(),
                        t("还没有容器"),
                        t("点击「运行容器」从镜像创建第一个容器，或使用启动模板一键部署常见服务"),
                    ))
                    .child(
                        btn_primary("empty-run-container", Some("rocket"), t("运行第一个容器"))
                            .on_click(cx.listener(|this, _, _, cx| this.open_run_modal(None, cx))),
                    ),
            );
        } else if filtered.is_empty() {
            table = table.child(empty_state(
                "search",
                theme::faint(),
                t("没有匹配的容器"),
                t("尝试更换筛选条件，或清空搜索关键字重新查看"),
            ));
            table = table.child(
                div().flex().justify_center().pb(px(28.)).child(
                    btn_secondary("containers-reset-filter", Some("rotate-ccw"), t("重置筛选"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.container_filter = ContainerFilter::All;
                            this.clear_query(cx);
                        })),
                ),
            );
        } else {
            // header
            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(42.))
                    .px(px(14.))
                    .bg(theme::surface2().opacity(0.5))
                    .border_b_1()
                    .border_color(theme::border())
                    .child(div().w(px(25.)).flex_none().child(
                        checkbox("select-all-containers", all_selected).on_click(
                            cx.listener(|this, _, _, cx| this.toggle_select_all_visible(cx)),
                        ),
                    ))
                    .child(div().flex_1().min_w(px(170.)).child(th(t("容器 / ID"))))
                    .child(div().flex_1().min_w(px(130.)).child(th(t("镜像 / 状态"))))
                    .child(div().w(px(92.)).flex_none().child(th(t("状态"))))
                    .child(div().w(px(146.)).flex_none().child(th(t("端口"))))
                    .child(div().w(px(56.)).flex_none().text_right().child(th("CPU")))
                    .child(
                        div()
                            .w(px(72.))
                            .flex_none()
                            .text_right()
                            .child(th(t("内存"))),
                    )
                    .child(
                        div()
                            .w(px(80.))
                            .flex_none()
                            .text_right()
                            .child(th(t("创建"))),
                    )
                    .child(
                        div()
                            .w(px(152.))
                            .flex_none()
                            .text_right()
                            .child(th(t("操作"))),
                    ),
            );

            for (i, c) in filtered.iter().enumerate() {
                let selected = self.selected_containers.contains(&c.id);
                let stats = sn.stats_for(&c.id);
                let running_row = c.is_running();
                let cpu = if running_row {
                    stats
                        .map(|s| format!("{:.1}%", s.cpu_percent))
                        .unwrap_or_else(|| "0.0%".into())
                } else {
                    "—".into()
                };
                let mem = if running_row {
                    stats
                        .map(|s| format_bytes(s.mem_usage))
                        .unwrap_or_else(|| "—".into())
                } else {
                    "—".into()
                };
                let created = c
                    .created_ts
                    .map(relative_from_epoch)
                    .unwrap_or_else(|| c.created.clone());
                let selected_bg = if selected {
                    theme::accent_surface()
                } else {
                    theme::accent_surface().opacity(0.0)
                };
                let project = c.project().map(|p| p.to_string());
                let service = c.service().map(|p| p.to_string());
                let open_id = c.id.clone();
                let sel_id = c.id.clone();

                let mut name_col = div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .min_w(px(0.))
                    .child(
                        div().flex().items_center().gap(px(6.)).child(
                            div()
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text())
                                .child(c.name.clone()),
                        ),
                    )
                    .child(
                        div()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(theme::faint())
                            .child(c.short_id()),
                    );
                if let Some(p) = &project {
                    name_col = name_col.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .text_size(px(10.))
                            .text_color(theme::purple())
                            .child(icon("boxes").size(px(11.)))
                            .child(p.clone()),
                    );
                }

                let image_sub = if let Some(svc) = &service {
                    format!("#{svc}")
                } else if !c.status.is_empty() {
                    c.status.clone()
                } else {
                    c.state_label().to_string()
                };

                // Action buttons
                let (toggle_icon, toggle_verb, toggle_color) = if running_row {
                    ("square", "stop", theme::amber())
                } else {
                    ("play", "start", theme::green())
                };
                let id_toggle = c.id.clone();
                let name_toggle = c.name.clone();
                let id_restart = c.id.clone();
                let name_restart = c.name.clone();
                let id_logs = c.id.clone();
                let id_term = c.id.clone();
                let id_del = c.id.clone();
                let name_del = c.name.clone();

                let mut actions = div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(1.))
                    .w(px(152.))
                    .flex_none()
                    .child(
                        icon_btn(
                            format!("c-act-toggle-{i}"),
                            toggle_icon,
                            toggle_color,
                            toggle_color,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.do_container_action(
                                id_toggle.clone(),
                                name_toggle.clone(),
                                toggle_verb,
                                cx,
                            );
                        })),
                    )
                    .child(
                        icon_btn(
                            format!("c-act-restart-{i}"),
                            "rotate-cw",
                            theme::muted(),
                            theme::blue(),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.do_container_action(
                                id_restart.clone(),
                                name_restart.clone(),
                                "restart",
                                cx,
                            );
                        })),
                    )
                    .child(
                        icon_btn(
                            format!("c-act-logs-{i}"),
                            "scroll-text",
                            theme::muted(),
                            theme::text(),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.open_container(id_logs.clone(), ContainerTab::Logs, cx);
                        })),
                    );
                if running_row {
                    actions = actions.child(
                        icon_btn(
                            format!("c-act-term-{i}"),
                            "square-terminal",
                            theme::muted(),
                            theme::text(),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.open_container(id_term.clone(), ContainerTab::Terminal, cx);
                        })),
                    );
                } else {
                    actions = actions.child(icon_btn_disabled(
                        format!("c-act-term-{i}"),
                        "square-terminal",
                    ));
                }
                actions = actions.child(
                    icon_btn(
                        format!("c-act-delete-{i}"),
                        "trash-2",
                        theme::muted(),
                        theme::red(),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.ask_remove_container(id_del.clone(), name_del.clone(), cx);
                    })),
                );

                let row = div()
                    .id(format!("container-row-{i}"))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(60.))
                    .px(px(14.))
                    .bg(selected_bg)
                    .border_b_1()
                    .border_color(theme::border().opacity(0.55))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::surface_hover()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_container(open_id.clone(), ContainerTab::Overview, cx);
                    }))
                    .child(div().w(px(25.)).flex_none().child(
                        checkbox(format!("c-sel-{i}"), selected).on_click(cx.listener(
                            move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_container_selected(&sel_id, cx);
                            },
                        )),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .flex_1()
                            .min_w(px(170.))
                            .child(dot(theme::state_color(&c.state), 8.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(name_col),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .flex_1()
                            .min_w(px(130.))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme::text().opacity(0.86))
                                    .truncate()
                                    .child(c.image.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(if service.is_some() {
                                        theme::purple()
                                    } else {
                                        theme::faint()
                                    })
                                    .truncate()
                                    .child(image_sub),
                            ),
                    )
                    .child(
                        div()
                            .w(px(92.))
                            .flex_none()
                            .child(state_pill(&c.state, c.state_label())),
                    )
                    .child(
                        div()
                            .w(px(146.))
                            .flex_none()
                            .truncate()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(if c.ports.iter().any(|p| p.public()) {
                                theme::accent().opacity(0.88)
                            } else {
                                theme::faint()
                            })
                            .child(ports_compact(c)),
                    )
                    .child(
                        div()
                            .w(px(56.))
                            .flex_none()
                            .text_right()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(11.))
                            .text_color(if running_row {
                                theme::accent()
                            } else {
                                theme::faint()
                            })
                            .child(cpu),
                    )
                    .child(
                        div()
                            .w(px(72.))
                            .flex_none()
                            .text_right()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(11.))
                            .text_color(if running_row {
                                theme::text().opacity(0.9)
                            } else {
                                theme::faint()
                            })
                            .child(mem),
                    )
                    .child(
                        div()
                            .w(px(80.))
                            .flex_none()
                            .text_right()
                            .text_size(px(10.5))
                            .text_color(theme::faint())
                            .child(created),
                    )
                    .child(actions);
                table = table.child(row);
            }
            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(16.))
                    .py(px(11.))
                    .text_size(px(11.))
                    .text_color(theme::faint())
                    .child(tf!(
                        "共 {} 个容器 · 运行中 {} · 当前显示 {} 个",
                        all.len(),
                        running,
                        filtered.len()
                    ))
                    .child(t("点击任意行查看详情、日志与容器内终端")),
            );
        }

        div()
            .id("containers-page")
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
                    .when_some(bulk_bar, |d, b| d.child(b))
                    .child(table),
            )
            .into_any_element()
    }
}
