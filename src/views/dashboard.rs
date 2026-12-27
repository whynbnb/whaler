use crate::app::*;
use crate::assets::icon;
use crate::backend::models::*;
use crate::charts::resource_chart;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, Rgba, div, linear_color_stop, linear_gradient, px};

fn mini_info(label: &'static str, value: String) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .min_w(px(0.))
        .child(
            div()
                .text_size(px(10.))
                .text_color(theme::faint())
                .child(label),
        )
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::text().opacity(0.92))
                .truncate()
                .child(if value.is_empty() {
                    "—".into()
                } else {
                    value
                }),
        )
        .into_any_element()
}

impl Whaler {
    pub(crate) fn render_dashboard(&self, cx: &mut Context<Self>) -> AnyElement {
        let sn = &self.snapshot;
        let profile = self
            .config
            .active()
            .cloned()
            .unwrap_or_else(|| Profile::local(EngineKind::Docker));
        let info = &sn.info;
        let running = sn.containers.iter().filter(|c| c.is_running()).count();
        let total = sn.containers.len();
        let stopped = total.saturating_sub(running);
        let image_bytes: u64 = sn.images.iter().map(|i| i.size_bytes).sum();
        let volume_bytes = sn
            .disk
            .iter()
            .find(|r| r.kind == "Local Volumes")
            .map(|r| r.size_bytes)
            .unwrap_or(0);
        let custom_nets = sn
            .networks
            .iter()
            .filter(|n| !matches!(n.name.as_str(), "bridge" | "host" | "none" | "podman"))
            .count();

        // ── Hero ──
        let metrics_line = format!(
            "{} {} · {} · {} · {} vCPU / {}",
            profile.kind.display(),
            info.version,
            if info.os.is_empty() {
                t("未知系统")
            } else {
                &info.os
            },
            if info.arch.is_empty() {
                "—"
            } else {
                &info.arch
            },
            info.cpus,
            format_bytes(info.mem_total),
        );
        let mut badges = div().flex().items_center().gap(px(6.));
        badges = badges
            .child(pill_icon(
                "circle-check",
                t("引擎在线"),
                theme::green(),
                theme::green_soft(),
            ))
            .child(pill(
                profile.kind.display(),
                theme::engine_color(profile.kind),
                theme::surface2(),
            ));
        if info.rootless {
            badges = badges.child(pill("Rootless", theme::amber(), theme::amber_soft()));
        }
        let hero = div()
            .relative()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .p(px(22.))
            .rounded(px(16.))
            .border_1()
            .border_color(theme::hero_border())
            .bg(linear_gradient(
                108.,
                linear_color_stop(theme::hero_bg_start(), 0.),
                linear_color_stop(theme::hero_bg_end(), 1.),
            ))
            .child(
                div()
                    .absolute()
                    .right(px(150.))
                    .top(px(-38.))
                    .text_color(theme::accent().opacity(0.06))
                    .child(
                        icon("whale")
                            .size(px(200.))
                            .text_color(theme::accent().opacity(0.06)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .min_w(px(0.))
                    .child(badges)
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .truncate()
                            .child(tf!("一切尽在掌握，{}", profile.name)),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::muted())
                            .truncate()
                            .child(metrics_line),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_none()
                    .child(
                        btn_primary("dash-run", Some("rocket"), t("运行容器"))
                            .on_click(cx.listener(|this, _, _, cx| this.open_run_modal(None, cx))),
                    )
                    .child(
                        btn_secondary("dash-pull", Some("download"), t("拉取镜像"))
                            .on_click(cx.listener(|this, _, _, cx| this.open_pull_modal(None, cx))),
                    )
                    .child(
                        btn_secondary("dash-audit", Some("shield-check"), t("安全巡检")).on_click(
                            cx.listener(|this, _, _, cx| this.navigate(Page::Security, cx)),
                        ),
                    ),
            );

        // ── Metric cards ──
        let metric = |id: &'static str,
                      icon_name: &'static str,
                      color: Rgba,
                      label: &'static str,
                      value: String,
                      sub: String,
                      page: Page,
                      cx: &mut Context<Self>| {
            card_pad()
                .id(id)
                .flex()
                .items_center()
                .gap(px(13.))
                .flex_1()
                .min_w(px(0.))
                .cursor_pointer()
                .hover(|s| s.bg(theme::surface2()).border_color(theme::border_hi()))
                .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_none()
                        .size(px(42.))
                        .rounded(px(12.))
                        .bg(color.opacity(0.13))
                        .text_color(color)
                        .child(icon(icon_name).size(px(21.)).text_color(color)),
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
                                .text_size(px(11.5))
                                .text_color(theme::muted())
                                .child(label),
                        )
                        .child(
                            div().flex().items_center().gap(px(6.)).child(
                                div()
                                    .text_size(px(24.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .line_height(px(28.))
                                    .child(value),
                            ),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(theme::faint())
                                .truncate()
                                .child(sub),
                        ),
                )
                .child(
                    icon("chevron-right")
                        .size(px(16.))
                        .text_color(theme::faint()),
                )
                .into_any_element()
        };
        let metrics_row = div()
            .flex()
            .items_stretch()
            .gap(px(14.))
            .w_full()
            .child(metric(
                "metric-containers",
                "container",
                theme::green(),
                t("容器"),
                running.to_string(),
                tf!("运行中 · 共 {} 个 · {} 个已停止", total, stopped),
                Page::Containers,
                cx,
            ))
            .child(metric(
                "metric-images",
                "layers",
                theme::blue(),
                t("本地镜像"),
                sn.images.len().to_string(),
                tf!("占用 {} · 更新检查见镜像页", format_bytes(image_bytes)),
                Page::Images,
                cx,
            ))
            .child(metric(
                "metric-volumes",
                "database",
                theme::purple(),
                t("数据卷"),
                sn.volumes.len().to_string(),
                tf!("占用 {}", format_bytes(volume_bytes)),
                Page::Volumes,
                cx,
            ))
            .child(metric(
                "metric-networks",
                "network",
                theme::amber(),
                t("网络"),
                sn.networks.len().to_string(),
                tf!("其中自定义网络 {} 个", custom_nets),
                Page::Networks,
                cx,
            ));

        // ── Resource chart card ──
        let cpu_vec: Vec<f32> = self.cpu_history.iter().cloned().collect();
        let mem_vec: Vec<u64> = self.mem_history.iter().cloned().collect();
        let mut cur_cpu = cpu_vec.last().cloned().unwrap_or(0.0);
        if cur_cpu.abs() < 0.005 {
            cur_cpu = 0.0;
        }
        let cur_mem = mem_vec.last().cloned().unwrap_or(0);
        let has_data = cpu_vec.iter().any(|v| *v > 0.001) || mem_vec.iter().any(|v| *v > 0);
        let samples = cpu_vec.len();
        let refresh_note = if self.config.refresh_secs == 0 {
            t("自动刷新已关闭 · 使用 Ctrl R 手动刷新").to_string()
        } else {
            tf!(
                "每 {} 秒自动刷新 · 保留最近 {} 次采样",
                self.config.refresh_secs,
                samples
            )
        };
        let mut chart_area = div().relative().flex_1().min_h(px(150.)).w_full();
        if has_data {
            chart_area = chart_area.child(resource_chart(cpu_vec, mem_vec));
        } else {
            chart_area = chart_area.child(resource_chart(cpu_vec, mem_vec)).child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::muted())
                            .child(t("暂无运行中容器的资源数据")),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::faint())
                            .child(t("启动容器后，这里会绘制 CPU 与内存的实时趋势")),
                    ),
            );
        }
        let chart_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(10.))
            .flex_1()
            .min_w(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(t("资源趋势")),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(theme::faint())
                                    .child(tf!("当前运行中容器 {} 个", sn.stats.len())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(14.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(dot(theme::accent(), 7.))
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(theme::muted())
                                            .child("CPU"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .font_family(theme::FONT_MONO)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .child(format!("{cur_cpu:.1}%")),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(dot(theme::blue(), 7.))
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(theme::muted())
                                            .child(t("内存")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .font_family(theme::FONT_MONO)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .child(format_bytes(cur_mem)),
                                    ),
                            ),
                    ),
            )
            .child(chart_area)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(2.))
                    .text_size(px(10.5))
                    .text_color(theme::faint())
                    .child(refresh_note)
                    .child(tf!(
                        "最后更新 {}",
                        self.last_updated
                            .map(relative_from_epoch)
                            .unwrap_or_else(|| "—".into())
                    )),
            );

        // ── Engine info card ──
        let engine_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(340.))
            .flex_none()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("引擎信息")),
                    )
                    .child(pill(
                        profile.kind.display(),
                        theme::engine_color(profile.kind),
                        theme::surface2(),
                    )),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap(px(11.))
                    .w_full()
                    .child(mini_info(t("版本"), info.version.clone()))
                    .child(mini_info(
                        t("运行环境"),
                        if info.os.is_empty() {
                            t("未知").into()
                        } else {
                            info.os.clone()
                        },
                    ))
                    .child(mini_info(t("架构"), info.arch.clone()))
                    .child(mini_info(
                        t("计算资源"),
                        format!("{} vCPU · {}", info.cpus, format_bytes(info.mem_total)),
                    ))
                    .child(mini_info(t("存储驱动"), info.driver.clone()))
                    .child(mini_info("Cgroup", info.cgroup.clone()))
                    .child(mini_info(t("运行时"), info.runtime.clone()))
                    .child(mini_info(t("日志驱动"), info.log_driver.clone()))
                    .child(mini_info(t("网络后端"), info.network_backend.clone()))
                    .child(mini_info(t("主机名"), info.hostname.clone()))
                    .child(mini_info(
                        t("隔离模式"),
                        if info.rootless {
                            t("Rootless 无根").into()
                        } else {
                            "Rootful".into()
                        },
                    ))
                    .child(mini_info(t("内核"), info.kernel.clone())),
            )
            .child(div().w_full().h(px(1.)).bg(theme::border()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .text_size(px(10.5))
                    .text_color(theme::faint())
                    .child(icon("hard-drive").size(px(13.)))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .font_family(theme::FONT_MONO)
                            .child(info.root_dir.clone()),
                    ),
            );

        let middle_row = div()
            .flex()
            .items_stretch()
            .gap(px(14.))
            .w_full()
            .child(chart_card)
            .child(engine_card);

        // ── Container overview ──
        let mut clist = div().flex().flex_col().w_full();
        if sn.containers.is_empty() {
            clist = clist.child(empty_state(
                "container",
                theme::blue(),
                t("还没有容器"),
                t("从右侧模板一键启动，或点击「运行容器」从任意镜像创建"),
            ));
        } else {
            for (i, c) in sn.containers.iter().take(5).enumerate() {
                let id = c.id.clone();
                let stats = sn.stats_for(&c.id);
                let cpu = stats
                    .map(|s| format!("{:.1}%", s.cpu_percent))
                    .unwrap_or_else(|| "—".into());
                let mem = stats
                    .map(|s| format_bytes(s.mem_usage))
                    .unwrap_or_else(|| "—".into());
                let created = c
                    .created_ts
                    .map(relative_from_epoch)
                    .unwrap_or_else(|| c.created.clone());
                let row = div()
                    .id(format!("dash-container-{i}"))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .w_full()
                    .px(px(8.))
                    .py(px(9.))
                    .rounded(px(10.))
                    .cursor_pointer()
                    .border_b_1()
                    .border_color(theme::border().opacity(0.55))
                    .hover(|s| s.bg(theme::surface2()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_container(id.clone(), ContainerTab::Overview, cx);
                    }))
                    .child(dot(theme::state_color(&c.state), 7.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .truncate()
                                    .child(c.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::faint())
                                    .truncate()
                                    .child(c.image.clone()),
                            ),
                    )
                    .child(
                        div()
                            .w(px(110.))
                            .flex_none()
                            .truncate()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(theme::muted())
                            .child(c.ports_text()),
                    )
                    .child(state_pill(&c.state, c.state_label()))
                    .child(
                        div()
                            .w(px(52.))
                            .flex_none()
                            .text_right()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(11.))
                            .text_color(if c.is_running() {
                                theme::accent()
                            } else {
                                theme::faint()
                            })
                            .child(cpu),
                    )
                    .child(
                        div()
                            .w(px(66.))
                            .flex_none()
                            .text_right()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(11.))
                            .text_color(if c.is_running() {
                                theme::text().opacity(0.9)
                            } else {
                                theme::faint()
                            })
                            .child(mem),
                    )
                    .child(
                        div()
                            .w(px(76.))
                            .flex_none()
                            .text_right()
                            .text_size(px(10.5))
                            .text_color(theme::faint())
                            .child(created),
                    )
                    .child(
                        icon("chevron-right")
                            .size(px(15.))
                            .text_color(theme::faint()),
                    );
                clist = clist.child(row);
            }
        }
        let containers_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(8.))
            .flex_1()
            .min_w(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("容器概览")),
                    )
                    .child(
                        btn_ghost_sm("dash-all-containers", Some("chevron-right"), t("全部容器"))
                            .on_click(
                                cx.listener(|this, _, _, cx| this.navigate(Page::Containers, cx)),
                            ),
                    ),
            )
            .child(clist);

        // ── Right rail: templates + recent events ──
        let mut templates_col = div().flex().flex_col().gap(px(2.));
        for (i, p) in self.config.presets.iter().take(4).enumerate() {
            let spec = p.spec.clone();
            templates_col = templates_col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(6.))
                    .py(px(6.))
                    .rounded(px(9.))
                    .hover(|s| s.bg(theme::surface2()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .size(px(30.))
                            .rounded(px(8.))
                            .bg(theme::accent_soft())
                            .text_color(theme::accent())
                            .child(icon("rocket").size(px(15.))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .truncate()
                                    .child(crate::i18n::tr(&p.name).to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::faint())
                                    .truncate()
                                    .child(crate::i18n::tr(&p.description).to_string()),
                            ),
                    )
                    .child(
                        icon_btn(
                            format!("dash-tpl-run-{i}"),
                            "play",
                            theme::accent(),
                            theme::accent(),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_run_modal(Some(spec.clone()), cx);
                        })),
                    ),
            );
        }
        if self.config.presets.is_empty() {
            templates_col = templates_col.child(
                div()
                    .px(px(6.))
                    .py(px(14.))
                    .text_size(px(11.5))
                    .text_color(theme::faint())
                    .child(t(
                        "还没有启动模板。运行容器时勾选「保存为启动模板」即可创建。",
                    )),
            );
        }
        let templates_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("快速启动模板")),
                    )
                    .child(
                        btn_ghost_sm("dash-tpl-manage", Some("settings"), t("管理"))
                            .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
                    ),
            )
            .child(templates_col);

        let mut ev_col = div().flex().flex_col().gap(px(2.));
        if self.events.is_empty() {
            ev_col = ev_col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(6.))
                    .py(px(14.))
                    .text_size(px(11.5))
                    .text_color(theme::faint())
                    .child(dot(
                        if self.events_following {
                            theme::green()
                        } else {
                            theme::faint()
                        },
                        6.,
                    ))
                    .child(if self.events_following {
                        t("正在监听引擎事件，启动或停止一个容器试试")
                    } else {
                        t("事件流已暂停，可在「事件流」页面恢复")
                    }),
            );
        } else {
            for ev in self.events.iter().take(5) {
                let color = event_action_color(&ev.action);
                let subtitle = if ev.image.is_empty() {
                    ev.actor_id.clone()
                } else {
                    ev.image.clone()
                };
                ev_col = ev_col.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(6.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .child(
                            div()
                                .flex_none()
                                .w(px(52.))
                                .text_center()
                                .py(px(2.))
                                .rounded(px(5.))
                                .bg(color.opacity(0.13))
                                .text_color(color)
                                .font_family(theme::FONT_MONO)
                                .text_size(px(9.5))
                                .child(short_action(&ev.action)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(px(0.))
                                .gap(px(1.))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::text().opacity(0.92))
                                        .truncate()
                                        .child(if ev.name.is_empty() {
                                            short_id(&ev.actor_id)
                                        } else {
                                            ev.name.clone()
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(theme::faint())
                                        .truncate()
                                        .child(subtitle),
                                ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(10.))
                                .text_color(theme::faint())
                                .child(ev.timestamp_text()),
                        ),
                );
            }
        }
        let events_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(t("最近事件")),
                            )
                            .child(dot(
                                if self.events_following {
                                    theme::green()
                                } else {
                                    theme::faint()
                                },
                                6.,
                            )),
                    )
                    .child(
                        btn_ghost_sm("dash-all-events", Some("chevron-right"), t("事件流"))
                            .on_click(
                                cx.listener(|this, _, _, cx| this.navigate(Page::Events, cx)),
                            ),
                    ),
            )
            .child(ev_col);

        let right_rail = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .w(px(340.))
            .flex_none()
            .child(templates_card)
            .child(events_card);

        let bottom_row = div()
            .flex()
            .items_start()
            .gap(px(14.))
            .w_full()
            .child(containers_card)
            .child(right_rail);

        div()
            .id("page-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .p(px(26.))
                    .pb(px(34.))
                    .w_full()
                    .child(hero)
                    .child(metrics_row)
                    .child(middle_row)
                    .child(bottom_row),
            )
            .into_any_element()
    }
}

pub(crate) fn event_action_color(action: &str) -> Rgba {
    let a = action.to_ascii_lowercase();
    if a.contains("die")
        || a.contains("kill")
        || a.contains("destroy")
        || a.contains("remove")
        || a.contains("delete")
        || a.contains("oom")
    {
        theme::red()
    } else if a.contains("stop")
        || a.contains("pause")
        || a.contains("disconnect")
        || a.contains("unpause")
        || a.contains("untag")
    {
        theme::amber()
    } else if a.contains("start")
        || a.contains("create")
        || a.contains("restart")
        || a.contains("connect")
        || a.contains("pull")
    {
        theme::green()
    } else if a.contains("exec")
        || a.contains("attach")
        || a.contains("update")
        || a.contains("tag")
        || a.contains("mount")
    {
        theme::blue()
    } else {
        theme::muted()
    }
}

pub(crate) fn short_action(action: &str) -> String {
    let a = action.split(':').next().unwrap_or(action);
    let s = a.trim();
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
