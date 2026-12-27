use crate::app::*;
use crate::assets::icon;
use crate::backend::models::*;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Rgba, div, px};

fn info_card(title: &'static str, rows: Vec<Div>) -> Div {
    card_pad()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(section_label(title))
        .child(div().w(px(100.)).h(px(6.)))
        .children(rows)
}

fn error_banner(err: &str, cx: &mut Context<Whaler>, retry_id: &'static str) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .w_full()
        .p(px(12.))
        .rounded(px(10.))
        .bg(theme::red_soft())
        .border_1()
        .border_color(theme::red().opacity(0.3))
        .text_size(px(11.5))
        .line_height(px(18.))
        .text_color(theme::red())
        .child(icon("triangle-alert").size(px(15.)).flex_none())
        .child(div().flex_1().min_w(px(0.)).child(err.to_string()))
        .child(
            btn_ghost_sm(retry_id, Some("rotate-cw"), t("重试"))
                .on_click(cx.listener(|this, _, _, cx| this.reload_focus_detail(cx))),
        )
        .into_any_element()
}

fn is_secret_key(key: &str) -> bool {
    let k = key.to_ascii_uppercase();
    [
        "PASSWORD",
        "PASSWD",
        "SECRET",
        "TOKEN",
        "API_KEY",
        "APIKEY",
        "PRIVATE_KEY",
        "ACCESS_KEY",
        "CREDENTIAL",
    ]
    .iter()
    .any(|n| k.contains(n))
}

fn stat_tile(
    icon_name: &'static str,
    color: Rgba,
    label: &'static str,
    value: String,
    sub: String,
) -> AnyElement {
    card_pad()
        .flex()
        .items_center()
        .gap(px(11.))
        .flex_1()
        .min_w(px(0.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .size(px(38.))
                .rounded(px(11.))
                .bg(color.opacity(0.13))
                .text_color(color)
                .child(icon(icon_name).size(px(19.))),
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
                        .text_size(px(11.))
                        .text_color(theme::muted())
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(19.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .truncate()
                        .child(value),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(theme::faint())
                        .truncate()
                        .child(sub),
                ),
        )
        .into_any_element()
}

impl Whaler {
    pub(crate) fn render_container_detail(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(focus) = self.focus.as_ref() else {
            return div().into_any_element();
        };
        let sn = &self.snapshot;
        let detail = focus.detail.as_ref();
        let snap_c = sn.container(&focus.id);
        let name = detail
            .map(|d| d.name.clone())
            .or_else(|| snap_c.map(|c| c.name.clone()))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| short_id(&focus.id));
        let cid = detail
            .map(|d| d.id.clone())
            .or_else(|| snap_c.map(|c| c.id.clone()))
            .unwrap_or_else(|| focus.id.clone());
        let state = detail
            .map(|d| d.state.clone())
            .or_else(|| snap_c.map(|c| c.state.clone()))
            .unwrap_or_else(|| "exited".into());
        let state_label = Container {
            state: state.clone(),
            ..Default::default()
        }
        .state_label();
        let image = detail
            .map(|d| d.image.clone())
            .or_else(|| snap_c.map(|c| c.image.clone()))
            .unwrap_or_default();
        let status_text = detail
            .map(|d| {
                let mut parts = vec![];
                if !d.status.is_empty() {
                    parts.push(d.status.clone());
                }
                if !d.health.is_empty() && d.health != "none" {
                    parts.push(tf!("健康检查: {}", d.health));
                }
                parts.join(" · ")
            })
            .or_else(|| snap_c.map(|c| c.status.clone()))
            .unwrap_or_default();
        let created = detail
            .map(|d| d.created.clone())
            .or_else(|| {
                snap_c.map(|c| {
                    c.created_ts
                        .map(relative_from_epoch)
                        .unwrap_or_else(|| c.created.clone())
                })
            })
            .unwrap_or_default();
        let project = snap_c.and_then(|c| c.project().map(|p| p.to_string()));
        let is_running = detail
            .map(|d| d.running)
            .or_else(|| snap_c.map(|c| c.is_running()))
            .unwrap_or(false);
        let is_paused = detail
            .map(|d| d.paused)
            .unwrap_or_else(|| state == "paused");
        let is_active = is_running || is_paused || state == "restarting";
        let short = short_id(&cid);
        let tab = focus.tab;

        // ── Header card ──
        let id_toggle = cid.clone();
        let name_toggle = name.clone();
        let (toggle_verb, toggle_label, toggle_icon) = if is_paused {
            ("unpause", t("恢复"), "play")
        } else if is_running || state == "restarting" {
            ("stop", t("停止"), "square")
        } else {
            ("start", t("启动"), "play")
        };
        let id_pause = cid.clone();
        let name_pause = name.clone();
        let id_kill = cid.clone();
        let name_kill = name.clone();
        let id_resources = cid.clone();
        let name_resources = name.clone();
        let id_commit = cid.clone();
        let name_commit = name.clone();
        let image_commit = image.clone();
        let id_export = cid.clone();
        let name_export = name.clone();
        let id_restart = cid.clone();
        let name_restart = name.clone();
        let id_rename = cid.clone();
        let name_rename = name.clone();
        let _ = &id_rename;
        let id_copy = cid.clone();
        let id_del = cid.clone();
        let name_del = name.clone();

        let mut name_row = div()
            .flex()
            .items_center()
            .gap(px(9.))
            .flex_wrap()
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::text())
                    .child(name.clone()),
            )
            .child(state_pill(&state, state_label));
        if let Some(p) = &project {
            name_row = name_row.child(pill_icon(
                "boxes",
                p.clone(),
                theme::purple(),
                theme::purple_soft(),
            ));
        }
        if let Some(d) = detail {
            if d.host.privileged {
                name_row = name_row.child(pill_icon(
                    "shield-alert",
                    t("特权模式"),
                    theme::red(),
                    theme::red_soft(),
                ));
            }
            if d.health == "unhealthy" {
                name_row = name_row.child(pill_icon(
                    "triangle-alert",
                    t("不健康"),
                    theme::red(),
                    theme::red_soft(),
                ));
            } else if d.health == "healthy" {
                name_row = name_row.child(pill_icon(
                    "shield-check",
                    t("健康"),
                    theme::green(),
                    theme::green_soft(),
                ));
            }
        }
        let mut sub_row = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .flex_wrap()
            .text_size(px(11.5))
            .text_color(theme::faint())
            .child(
                div()
                    .font_family(theme::FONT_MONO)
                    .text_color(theme::muted())
                    .child(image.clone()),
            )
            .child(dot(theme::faint(), 3.))
            .child(div().font_family(theme::FONT_MONO).child(short.clone()))
            .when(!created.is_empty(), |d| {
                d.child(dot(theme::faint(), 3.))
                    .child(div().child(tf!("创建于 {}", created)))
            });
        if !status_text.is_empty() {
            sub_row = sub_row
                .child(dot(theme::faint(), 3.))
                .child(div().child(status_text));
        }

        let header_buttons = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_wrap()
            .justify_end()
            .child(
                if is_active && !is_paused {
                    btn_secondary("detail-toggle", Some(toggle_icon), toggle_label)
                } else {
                    btn_primary("detail-toggle", Some(toggle_icon), toggle_label)
                }
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.do_container_action(
                        id_toggle.clone(),
                        name_toggle.clone(),
                        toggle_verb,
                        cx,
                    );
                })),
            )
            .when(is_running, |d| {
                d.child(
                    btn_secondary("detail-pause", Some("pause"), t("暂停")).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.do_container_action(
                                id_pause.clone(),
                                name_pause.clone(),
                                "pause",
                                cx,
                            );
                        },
                    )),
                )
            })
            .when(is_active, |d| {
                d.child(
                    btn_danger_ghost("detail-kill", Some("zap"), t("强制终止")).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.do_container_action(
                                id_kill.clone(),
                                name_kill.clone(),
                                "kill",
                                cx,
                            );
                        }),
                    ),
                )
            })
            .child(
                btn_secondary("detail-restart", Some("rotate-cw"), t("重启")).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.do_container_action(
                            id_restart.clone(),
                            name_restart.clone(),
                            "restart",
                            cx,
                        );
                    }),
                ),
            )
            .child(
                btn_secondary("detail-open-logs", Some("scroll-text"), t("日志")).on_click(
                    cx.listener(|this, _, _, cx| this.switch_focus_tab(ContainerTab::Logs, cx)),
                ),
            )
            .child(
                btn_secondary("detail-open-terminal", Some("square-terminal"), t("终端")).on_click(
                    cx.listener(|this, _, _, cx| this.switch_focus_tab(ContainerTab::Terminal, cx)),
                ),
            )
            .child(
                btn_ghost("detail-clone", Some("layers"), t("克隆"))
                    .on_click(cx.listener(|this, _, _, cx| this.clone_focus_container(cx))),
            )
            .child(
                btn_ghost("detail-rename", Some("file-text"), t("重命名")).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.open_rename_modal(id_rename.clone(), name_rename.clone(), cx);
                    },
                )),
            )
            .child(
                btn_ghost("detail-resources", Some("cpu"), t("调整资源")).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.open_container_update_modal(
                            id_resources.clone(),
                            name_resources.clone(),
                            cx,
                        );
                    },
                )),
            )
            .child(
                btn_ghost("detail-commit", Some("package"), t("提交镜像")).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.open_commit_container_modal(
                            id_commit.clone(),
                            name_commit.clone(),
                            image_commit.clone(),
                            cx,
                        );
                    },
                )),
            )
            .child(
                btn_ghost("detail-export", Some("download"), t("导出")).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.open_export_container_modal(
                            id_export.clone(),
                            name_export.clone(),
                            cx,
                        );
                    },
                )),
            )
            .child(
                btn_ghost("detail-copy-id", Some("copy"), t("复制 ID")).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.copy_text(id_copy.clone(), t("容器 ID"), cx);
                    },
                )),
            )
            .child(
                btn_danger_ghost("detail-delete", Some("trash-2"), t("删除")).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.ask_remove_container(id_del.clone(), name_del.clone(), cx);
                    }),
                ),
            );

        // ── Tabs ──
        let mut tabs = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .pt(px(4.))
            .border_t_1()
            .border_color(theme::border());
        for t in [
            ContainerTab::Overview,
            ContainerTab::Logs,
            ContainerTab::Terminal,
            ContainerTab::Files,
            ContainerTab::Config,
        ] {
            let active = tab == t;
            let mut b = div()
                .id(format!("detail-tab-{}", t.label()))
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(34.))
                .px(px(12.))
                .rounded(px(9.))
                .cursor_pointer()
                .text_size(px(12.5))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                });
            if active {
                b = b
                    .bg(theme::nav_active_bg())
                    .text_color(theme::accent())
                    .border_1()
                    .border_color(theme::nav_active_border());
            } else {
                b = b
                    .text_color(theme::muted())
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .hover(|s| s.bg(theme::surface2()).text_color(theme::text()));
            }
            b = b
                .child(icon(t.icon()).size(px(15.)))
                .child(t.label())
                .on_click(cx.listener(move |this, _, _, cx| this.switch_focus_tab(t, cx)));
            tabs = tabs.child(b);
        }

        let header_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .flex_wrap()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(13.))
                            .flex_1()
                            .min_w(px(280.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_none()
                                    .size(px(48.))
                                    .rounded(px(14.))
                                    .bg(theme::state_soft(&state))
                                    .text_color(theme::state_color(&state))
                                    .child(icon("container").size(px(25.))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(5.))
                                    .min_w(px(0.))
                                    .child(name_row)
                                    .child(sub_row),
                            ),
                    )
                    .child(header_buttons),
            )
            .child(tabs);

        // ── Tab body ──
        let body: AnyElement = match tab {
            ContainerTab::Overview => self.render_detail_overview(cx),
            ContainerTab::Logs => self.render_detail_logs(cx),
            ContainerTab::Terminal => self.render_detail_terminal(cx),
            ContainerTab::Files => self.render_detail_files(cx),
            ContainerTab::Config => self.render_detail_config(cx),
        };

        div()
            .id("detail-page")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .p(px(26.))
                    .pb(px(34.))
                    .w_full()
                    .child(
                        div().flex().items_center().w_full().child(
                            btn_ghost("detail-back", Some("arrow-left"), t("返回容器列表"))
                                .on_click(cx.listener(|this, _, _, cx| this.close_focus(cx))),
                        ),
                    )
                    .child(header_card)
                    .child(body),
            )
            .into_any_element()
    }

    fn render_detail_overview(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(focus) = self.focus.as_ref() else {
            return div().into_any_element();
        };
        let sn = &self.snapshot;
        let cid = focus
            .detail
            .as_ref()
            .map(|d| d.id.clone())
            .unwrap_or_else(|| focus.id.clone());
        let stats = sn.stats_for(&cid);
        let detail = focus.detail.as_ref();
        let is_running = detail
            .map(|d| d.running)
            .or_else(|| sn.container(&cid).map(|c| c.is_running()))
            .unwrap_or(false);

        // Stats row
        let cpu = if is_running {
            stats
                .map(|s| format!("{:.1}%", s.cpu_percent))
                .unwrap_or_else(|| "0.0%".into())
        } else {
            "—".into()
        };
        let mem = if is_running {
            stats
                .map(|s| format_bytes(s.mem_usage))
                .unwrap_or_else(|| "—".into())
        } else {
            "—".into()
        };
        let mem_sub = match (is_running, stats) {
            (true, Some(s)) if s.mem_limit > 0 => {
                tf!(
                    "限额 {} · {}%",
                    format_bytes(s.mem_limit),
                    format!("{:.1}", s.mem_percent)
                )
            }
            (true, Some(s)) => tf!(
                "网络 {} ↓ / {} ↑",
                format_bytes(s.net_in),
                format_bytes(s.net_out)
            ),
            _ => t("容器未运行").into(),
        };
        let pids = if is_running {
            stats
                .map(|s| s.pids.to_string())
                .unwrap_or_else(|| "—".into())
        } else {
            "—".into()
        };
        let restart_value = detail
            .map(|d| d.restart_count.to_string())
            .unwrap_or_else(|| "—".into());
        let restart_sub = detail
            .map(|d| {
                if d.exit_code != 0 {
                    tf!("最近退出码 {}", d.exit_code)
                } else {
                    t("无异常退出记录").into()
                }
            })
            .unwrap_or_else(|| t("等待配置数据").into());
        let stats_row = div()
            .flex()
            .items_stretch()
            .gap(px(12.))
            .w_full()
            .child(stat_tile(
                "cpu",
                theme::accent(),
                t("CPU 使用率"),
                cpu.clone(),
                t("实时采样").into(),
            ))
            .child(stat_tile(
                "hard-drive",
                theme::blue(),
                t("内存使用"),
                mem.clone(),
                mem_sub,
            ))
            .child(stat_tile(
                "activity",
                theme::purple(),
                t("进程数 (PIDs)"),
                pids,
                t("容器内进程").into(),
            ))
            .child(stat_tile(
                "rotate-cw",
                theme::amber(),
                t("重启次数"),
                restart_value,
                restart_sub,
            ));

        let cpu_history: Vec<f32> = focus.cpu_history.iter().copied().collect();
        let mem_history: Vec<u64> = focus.mem_history.iter().copied().collect();
        let trend_card: AnyElement = if cpu_history.len() >= 2 || mem_history.len() >= 2 {
            let mem_peak = mem_history.iter().copied().max().unwrap_or(0);
            let cpu_peak = cpu_history.iter().cloned().fold(0.0_f32, f32::max);
            card_pad()
                .flex()
                .flex_col()
                .gap(px(9.))
                .w_full()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .flex_wrap()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text())
                                        .child(t("容器资源趋势")),
                                )
                                .child(pill(
                                    tf!("最近 {} 次采样", cpu_history.len().max(mem_history.len())),
                                    theme::faint(),
                                    theme::surface2(),
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(12.))
                                .text_size(px(11.))
                                .text_color(theme::muted())
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.))
                                        .child(dot(theme::accent(), 6.))
                                        .child(tf!("CPU 峰值 {}", format!("{:.1}%", cpu_peak))),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.))
                                        .child(dot(theme::blue(), 6.))
                                        .child(tf!("内存峰值 {}", format_bytes(mem_peak))),
                                ),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(150.))
                        .child(crate::charts::resource_chart(cpu_history, mem_history)),
                )
                .into_any_element()
        } else {
            div().into_any_element()
        };

        let mut banners: Vec<AnyElement> = vec![];
        if focus.detail_loading && detail.is_none() {
            banners.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .w_full()
                    .px(px(12.))
                    .py(px(10.))
                    .rounded(px(10.))
                    .bg(theme::blue_soft())
                    .text_color(theme::blue())
                    .text_size(px(11.5))
                    .child(icon("loader-circle").size(px(15.)))
                    .child(t("正在读取容器配置与挂载信息…"))
                    .into_any_element(),
            );
        }
        if let Some(err) = &focus.detail_error {
            if detail.is_some() {
                banners.push(error_banner(
                    &tf!("刷新详情失败：{}", err),
                    cx,
                    "detail-overview-retry",
                ));
            } else {
                banners.push(error_banner(err, cx, "detail-overview-retry"));
            }
        }

        // Left column: basic info
        let mut basic_rows: Vec<Div> = vec![];
        if let Some(d) = detail {
            let cmd = {
                let mut parts = vec![];
                if !d.entrypoint.is_empty() {
                    parts.push(d.entrypoint.clone());
                }
                if !d.command.is_empty() {
                    parts.push(d.command.clone());
                }
                if parts.is_empty() {
                    "—".into()
                } else {
                    parts.join(" ")
                }
            };
            basic_rows.push(info_row(t("所用镜像"), d.image.clone(), true));
            basic_rows.push(info_row(t("镜像 ID"), short_id(&d.image_id), true));
            basic_rows.push(info_row(t("启动命令"), cmd, true));
            basic_rows.push(info_row(t("运行用户"), d.user.clone(), false));
            basic_rows.push(info_row(
                t("工作目录"),
                if d.working_dir.is_empty() {
                    "—".into()
                } else {
                    d.working_dir.clone()
                },
                true,
            ));
            basic_rows.push(info_row(
                t("主机名"),
                if d.hostname.is_empty() {
                    "—".into()
                } else {
                    d.hostname.clone()
                },
                true,
            ));
            let restart = if d.host.restart_policy.is_empty() || d.host.restart_policy == "no" {
                t("不自动重启").to_string()
            } else if d.host.restart_max > 0 {
                tf!("{} · 最多 {} 次", d.host.restart_policy, d.host.restart_max)
            } else {
                d.host.restart_policy.clone()
            };
            basic_rows.push(info_row(t("重启策略"), restart, false));
            basic_rows.push(info_row(
                t("网络模式"),
                if d.host.network_mode.is_empty() {
                    t("默认").into()
                } else {
                    d.host.network_mode.clone()
                },
                true,
            ));
            basic_rows.push(info_row(
                t("运行时 / 日志"),
                format!(
                    "{} · {}",
                    if d.host.runtime.is_empty() {
                        "—"
                    } else {
                        &d.host.runtime
                    },
                    if d.host.log_driver.is_empty() {
                        "—"
                    } else {
                        &d.host.log_driver
                    }
                ),
                false,
            ));
            basic_rows.push(info_row(
                t("PID / IPC 模式"),
                format!(
                    "{} · {}",
                    if d.host.pid_mode.is_empty() {
                        t("私有")
                    } else {
                        &d.host.pid_mode
                    },
                    if d.host.ipc_mode.is_empty() {
                        t("私有")
                    } else {
                        &d.host.ipc_mode
                    }
                ),
                false,
            ));
            basic_rows.push(info_row(t("开始运行"), d.started_at.clone(), false));
            if d.exit_code != 0 || d.state == "exited" {
                basic_rows.push(info_row(
                    t("退出码"),
                    tf!("{} · 结束于 {}", d.exit_code, d.finished_at),
                    false,
                ));
            }
            if d.oom_killed {
                basic_rows.push(info_row("OOM", t("容器曾因内存不足被内核终止"), false));
            }
            if !d.error.is_empty() {
                basic_rows.push(info_row(t("错误"), d.error.clone(), false));
            }
            if d.host.readonly_rootfs {
                basic_rows.push(info_row(t("根文件系统"), t("只读 (read-only)"), false));
            }
            if !d.host.cap_add.is_empty() {
                basic_rows.push(info_row("CapAdd", d.host.cap_add.join(", "), true));
            }
            if !d.host.cap_drop.is_empty() {
                basic_rows.push(info_row("CapDrop", d.host.cap_drop.join(", "), true));
            }
            if d.host.memory > 0 || d.host.nano_cpus > 0 {
                basic_rows.push(info_row(
                    t("资源限制"),
                    tf!(
                        "内存 {} · CPU {} 核",
                        if d.host.memory > 0 {
                            format_bytes(d.host.memory as u64)
                        } else {
                            t("不限").into()
                        },
                        format!("{:.2}", d.host.nano_cpus as f64 / 1_000_000_000.0)
                    ),
                    false,
                ));
            }
        } else {
            basic_rows.push(info_row(
                t("状态"),
                if focus.detail_loading {
                    t("正在读取…")
                } else {
                    t("暂无数据")
                },
                false,
            ));
        }
        let basic_card = info_card(t("基本信息"), basic_rows);

        // Ports card
        let ports: Vec<Port> = detail
            .map(|d| d.ports.clone())
            .or_else(|| sn.container(&cid).map(|c| c.ports.clone()))
            .unwrap_or_default();
        let mut port_rows: Vec<Div> = vec![];
        if ports.is_empty() {
            port_rows.push(info_row("", t("没有暴露或发布的端口"), false));
        } else {
            for p in &ports {
                port_rows.push(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .py(px(5.))
                        .child(
                            div()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(11.5))
                                .text_color(theme::text().opacity(0.9))
                                .child(p.host_binding()),
                        )
                        .child(pill(
                            if p.public() {
                                t("已发布")
                            } else {
                                t("仅暴露")
                            },
                            if p.public() {
                                theme::green()
                            } else {
                                theme::faint()
                            },
                            if p.public() {
                                theme::green_soft()
                            } else {
                                theme::surface2()
                            },
                        )),
                );
            }
        }
        let ports_card = info_card(t("端口映射"), port_rows);

        // Env card
        let mut env_rows: Vec<Div> = vec![];
        if let Some(d) = detail {
            if d.env.is_empty() {
                env_rows.push(info_row("", t("没有环境变量"), false));
            } else {
                for (k, v) in &d.env {
                    let masked = is_secret_key(k);
                    env_rows.push(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(10.))
                            .w_full()
                            .py(px(4.))
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(178.))
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(11.))
                                    .text_color(theme::blue().opacity(0.92))
                                    .child(format!("{k}=")),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(11.))
                                    .text_color(if masked {
                                        theme::faint()
                                    } else {
                                        theme::text().opacity(0.86)
                                    })
                                    .child(if masked {
                                        t("••••••••（已隐藏）").to_string()
                                    } else if v.is_empty() {
                                        t("（空）").into()
                                    } else {
                                        v.clone()
                                    }),
                            ),
                    );
                }
            }
        } else {
            env_rows.push(info_row("", t("正在读取…"), false));
        }
        let env_card = info_card(t("环境变量"), env_rows);

        // Right: mounts
        let mut mount_rows: Vec<Div> = vec![];
        if let Some(d) = detail {
            if d.mounts.is_empty() {
                mount_rows.push(info_row("", t("没有挂载数据卷或主机目录"), false));
            } else {
                for m in &d.mounts {
                    let is_vol = m.kind.eq_ignore_ascii_case("volume");
                    let src = if !m.name.is_empty() {
                        m.name.clone()
                    } else {
                        m.source.clone()
                    };
                    mount_rows.push(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(9.))
                            .w_full()
                            .py(px(6.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_none()
                                    .size(px(28.))
                                    .rounded(px(8.))
                                    .bg(if is_vol {
                                        theme::purple_soft()
                                    } else {
                                        theme::amber_soft()
                                    })
                                    .text_color(if is_vol {
                                        theme::purple()
                                    } else {
                                        theme::amber()
                                    })
                                    .child(
                                        icon(if is_vol { "database" } else { "folder" })
                                            .size(px(14.)),
                                    ),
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
                                            .font_family(theme::FONT_MONO)
                                            .text_size(px(11.5))
                                            .text_color(theme::text().opacity(0.92))
                                            .child(m.destination.clone()),
                                    )
                                    .child(
                                        div()
                                            .font_family(theme::FONT_MONO)
                                            .text_size(px(10.5))
                                            .text_color(theme::faint())
                                            .child(src.clone()),
                                    ),
                            )
                            .child(pill(
                                if m.rw { "rw" } else { "ro" },
                                if m.rw { theme::green() } else { theme::blue() },
                                if m.rw {
                                    theme::green_soft()
                                } else {
                                    theme::blue_soft()
                                },
                            )),
                    );
                }
            }
        } else {
            mount_rows.push(info_row("", t("正在读取…"), false));
        }
        let mounts_card = info_card(t("挂载"), mount_rows);

        // Right: networks
        let mut net_rows: Vec<Div> = vec![];
        if let Some(d) = detail {
            if d.networks.is_empty() {
                net_rows.push(info_row("", t("没有网络连接信息"), false));
            } else {
                for n in &d.networks {
                    net_rows.push(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .w_full()
                            .py(px(5.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_none()
                                    .size(px(28.))
                                    .rounded(px(8.))
                                    .bg(theme::amber_soft())
                                    .text_color(theme::amber())
                                    .child(icon("network").size(px(14.))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .child(n.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .font_family(theme::FONT_MONO)
                                            .text_size(px(10.5))
                                            .text_color(theme::faint())
                                            .child(format!(
                                                "{}{}{}",
                                                if n.ip.is_empty() { "—" } else { &n.ip },
                                                if n.gateway.is_empty() {
                                                    String::new()
                                                } else {
                                                    format!(" · gw {}", n.gateway)
                                                },
                                                if n.mac.is_empty() {
                                                    String::new()
                                                } else {
                                                    format!(" · {}", n.mac)
                                                }
                                            )),
                                    ),
                            ),
                    );
                }
            }
        } else {
            net_rows.push(info_row("", t("正在读取…"), false));
        }
        let networks_card = info_card(t("网络"), net_rows);

        // Right: labels
        let mut label_rows: Vec<Div> = vec![];
        if let Some(d) = detail {
            if d.labels.is_empty() {
                label_rows.push(info_row("", t("没有标签"), false));
            } else {
                for (k, v) in &d.labels {
                    label_rows.push(kv_row(k, v, 150.));
                }
            }
        } else {
            label_rows.push(info_row("", "—", false));
        }
        let labels_card = info_card(t("标签"), label_rows);

        let left_col = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .flex_1()
            .min_w(px(0.))
            .child(basic_card)
            .child(ports_card)
            .child(env_card);
        let right_col = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .flex_1()
            .min_w(px(0.))
            .child(mounts_card)
            .child(networks_card)
            .child(labels_card);

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(stats_row)
            .child(trend_card)
            .children(banners)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(left_col)
                    .child(right_col),
            )
            .into_any_element()
    }

    fn render_detail_logs(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(focus) = self.focus.as_ref() else {
            return div().into_any_element();
        };
        let following = focus.follow;
        let logs = focus.logs.clone();
        let log_loading = focus.log_loading;
        let log_error = focus.log_error.clone();
        let log_scroll = focus.log_scroll.clone();

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .w_full()
            .flex_wrap()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("容器日志")),
                    )
                    .child(pill("tail 500", theme::faint(), theme::surface2()))
                    .when(following, |d| {
                        d.child(pill_icon(
                            "activity",
                            t("实时跟随中"),
                            theme::green(),
                            theme::green_soft(),
                        ))
                    })
                    .when(log_loading, |d| {
                        d.child(pill_icon(
                            "loader-circle",
                            t("加载中"),
                            theme::blue(),
                            theme::blue_soft(),
                        ))
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        if following {
                            btn_soft_sm("logs-follow-toggle", Some("square"), t("暂停跟随"))
                        } else {
                            btn_secondary_sm("logs-follow-toggle", Some("play"), t("实时跟随"))
                        }
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_log_follow(cx))),
                    )
                    .child(
                        btn_secondary_sm("logs-refresh", Some("rotate-cw"), t("刷新"))
                            .on_click(cx.listener(|this, _, _, cx| this.load_focus_logs(cx))),
                    )
                    .child(
                        btn_ghost_sm("logs-copy", Some("copy"), t("复制日志")).on_click(
                            cx.listener(|this, _, _, cx| {
                                let text = this
                                    .focus
                                    .as_ref()
                                    .map(|f| f.logs.clone())
                                    .unwrap_or_default();
                                this.copy_text(text, t("容器日志"), cx);
                            }),
                        ),
                    ),
            );

        let mut body = div()
            .id("detail-logs-scroll")
            .flex()
            .flex_col()
            .w_full()
            .h(px(520.))
            .p(px(14.))
            .rounded(px(12.))
            .bg(theme::code_bg())
            .border_1()
            .border_color(theme::border())
            .font_family(theme::FONT_MONO)
            .text_size(px(11.5))
            .line_height(px(18.))
            .text_color(theme::code_text())
            .overflow_y_scroll()
            .track_scroll(&log_scroll);
        if let Some(err) = &log_error {
            body = body.child(
                div()
                    .text_color(theme::red())
                    .child(tf!("读取日志失败：{}", err)),
            );
        } else if log_loading && logs.is_empty() {
            body = body.child(div().text_color(theme::faint()).child(t("正在加载日志…")));
        } else if logs.is_empty() {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .text_color(theme::faint())
                    .child(t("暂无日志输出"))
                    .child(
                        div()
                            .font_family(theme::FONT_SANS)
                            .text_size(px(11.5))
                            .child(t("容器可能尚未产生输出，或日志已被引擎轮转清理")),
                    ),
            );
        } else {
            body = body.child(logs);
        }

        card_pad()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(toolbar)
            .child(body)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(10.5))
                    .text_color(theme::faint())
                    .child(if following {
                        t("实时跟随中：新日志会自动追加并滚动到底部")
                    } else {
                        t("静态日志快照：点击「实时跟随」持续接收新日志")
                    })
                    .child(t("已自动清理 ANSI 转义序列 · 最多保留约 20 万字符")),
            )
            .into_any_element()
    }

    fn render_detail_terminal(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(focus) = self.focus.as_ref() else {
            return div().into_any_element();
        };
        let input = focus.terminal_input.clone();
        let running = focus.terminal_running;
        let term_scroll = focus.terminal_scroll.clone();
        let cid = focus
            .detail
            .as_ref()
            .map(|d| d.id.clone())
            .unwrap_or_else(|| focus.id.clone());
        let is_running = focus
            .detail
            .as_ref()
            .map(|d| d.running)
            .or_else(|| self.snapshot.container(&cid).map(|c| c.is_running()))
            .unwrap_or(false);
        let profile = self
            .config
            .active()
            .cloned()
            .unwrap_or_else(|| Profile::local(EngineKind::Docker));
        let exec_hint = {
            let mut parts = vec![profile.binary.clone()];
            parts.extend(profile.exec_args());
            parts.push("exec".into());
            parts.push("-it".into());
            parts.push(cid.clone());
            parts.push("/bin/sh".into());
            parts
                .into_iter()
                .map(|p| shell_quote(&p))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let id_copy_exec = exec_hint.clone();

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .w_full()
            .flex_wrap()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("容器内终端")),
                    )
                    .child(pill("/bin/sh -c", theme::faint(), theme::surface2()))
                    .child(pill(t("非交互式命令"), theme::blue(), theme::blue_soft())),
            )
            .child(
                btn_ghost_sm("term-copy-exec", Some("copy"), t("复制 exec 命令")).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.copy_text(id_copy_exec.clone(), t("交互式 exec 命令"), cx);
                    }),
                ),
            );

        let mut chips = div().flex().items_center().gap(px(6.)).flex_wrap();
        for (i, (label, cmd)) in [
            (t("系统信息"), "uname -a"),
            (t("发行版"), "cat /etc/os-release"),
            (t("磁盘"), "df -h"),
            (t("环境变量"), "env | sort"),
            (t("进程"), "ps aux 2>/dev/null || ps"),
            (
                t("网络"),
                "ip addr 2>/dev/null || ifconfig 2>/dev/null || hostname -I",
            ),
        ]
        .iter()
        .enumerate()
        {
            let command = cmd.to_string();
            chips = chips.child(
                btn_secondary_sm(format!("term-quick-{i}"), None, *label).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.exec_terminal(command.clone(), cx);
                    },
                )),
            );
        }

        let mut out = div()
            .id("detail-terminal-scroll")
            .flex()
            .flex_col()
            .gap(px(5.))
            .w_full()
            .h(px(350.))
            .p(px(14.))
            .rounded(px(12.))
            .bg(theme::code_bg())
            .border_1()
            .border_color(theme::border())
            .font_family(theme::FONT_MONO)
            .text_size(px(12.))
            .line_height(px(19.))
            .overflow_y_scroll()
            .track_scroll(&term_scroll);
        if focus.terminal_lines.is_empty() {
            out = out.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .text_color(theme::faint())
                    .child(t("$ 输入命令并回车，在容器内以 /bin/sh -c 执行"))
                    .child(
                        div()
                            .font_family(theme::FONT_SANS)
                            .text_size(px(11.5))
                            .line_height(px(18.))
                            .child(t("适合查看文件、环境变量、网络与进程信息。需要交互式 shell 时，复制上方 exec 命令在本机终端运行。")),
                    ),
            );
        } else {
            for entry in &focus.terminal_lines {
                out = out.child(match entry {
                    TerminalEntry::Command(cmd) => div()
                        .flex()
                        .items_start()
                        .gap(px(7.))
                        .child(div().flex_none().text_color(theme::accent()).child("$"))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_color(theme::text())
                                .child(cmd.clone()),
                        ),
                    TerminalEntry::Output(text) => div()
                        .w_full()
                        .text_color(theme::code_text())
                        .child(text.clone()),
                    TerminalEntry::Error(err) => div()
                        .w_full()
                        .text_color(theme::red().opacity(0.92))
                        .child(err.clone()),
                });
            }
        }
        if running {
            out = out.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .text_size(px(11.5))
                    .text_color(theme::faint())
                    .child(
                        icon("loader-circle")
                            .size(px(14.))
                            .text_color(theme::accent()),
                    )
                    .child(t("正在执行…")),
            );
        }

        let mut card = card_pad()
            .flex()
            .flex_col()
            .gap(px(11.))
            .w_full()
            .child(toolbar)
            .child(chips)
            .child(out);
        let _ = &mut card;

        if is_running {
            let run_input = input.clone();
            card =
                card.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(9.))
                        .w_full()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .size(px(38.))
                                .rounded(px(9.))
                                .bg(theme::surface2())
                                .border_1()
                                .border_color(theme::border())
                                .font_family(theme::FONT_MONO)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::accent())
                                .child("$"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .child(input_box(&input, true, 40.)),
                        )
                        .child(btn_primary("term-run", Some("play"), t("执行")).on_click(
                            cx.listener(move |this, _, _, cx| {
                                let cmd = run_input.read(cx).value();
                                this.exec_terminal(cmd, cx);
                            }),
                        )),
                );
        } else {
            let id_start = cid.clone();
            let name_start = focus
                .detail
                .as_ref()
                .map(|d| d.name.clone())
                .unwrap_or_else(|| short_id(&cid));
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .p(px(12.))
                    .rounded(px(10.))
                    .bg(theme::amber_soft())
                    .border_1()
                    .border_color(theme::amber().opacity(0.28))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .text_size(px(12.))
                            .text_color(theme::amber())
                            .child(icon("triangle-alert").size(px(15.)))
                            .child(t("容器未运行，启动后才能执行命令")),
                    )
                    .child(
                        btn_primary_sm("term-start-container", Some("play"), t("启动容器"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.do_container_action(
                                    id_start.clone(),
                                    name_start.clone(),
                                    "start",
                                    cx,
                                );
                            })),
                    ),
            );
        }
        card.into_any_element()
    }

    fn render_detail_files(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(focus) = self.focus.as_ref() else {
            return div().into_any_element();
        };
        let input = focus.files_input.clone();
        let scroll = focus.files_scroll.clone();
        let cid = focus
            .detail
            .as_ref()
            .map(|d| d.id.clone())
            .unwrap_or_else(|| focus.id.clone());
        let name = focus
            .detail
            .as_ref()
            .map(|d| d.name.clone())
            .unwrap_or_else(|| cid.clone());
        let listing = focus.files_listing.clone();
        let loading = focus.files_loading;
        let error = focus.files_error.clone();
        let current_path = input.read(cx).value();
        let cid_download = cid.clone();
        let name_download = name.clone();
        let path_download = current_path.clone();
        let cid_upload = cid.clone();
        let name_upload = name.clone();
        let path_upload = current_path.clone();

        let header =
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .flex_wrap()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text())
                                .child(t("容器文件")),
                        )
                        .child(pill("ls / cp", theme::faint(), theme::surface2())),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .flex_wrap()
                        .child(
                            btn_secondary_sm("files-download", Some("download"), t("下载文件"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_container_copy_modal(
                                        cid_download.clone(),
                                        name_download.clone(),
                                        false,
                                        path_download.clone(),
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            btn_secondary_sm("files-upload", Some("upload"), t("上传文件"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_container_copy_modal(
                                        cid_upload.clone(),
                                        name_upload.clone(),
                                        true,
                                        path_upload.clone(),
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            btn_ghost_sm("files-refresh", Some("rotate-cw"), t("刷新列表"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let path = this
                                        .focus
                                        .as_ref()
                                        .map(|f| f.files_input.read(cx).value())
                                        .unwrap_or_else(|| "/".into());
                                    this.load_container_files(path, cx);
                                })),
                        ),
                );

        let browse = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(38.))
                    .px(px(11.))
                    .rounded(px(9.))
                    .bg(theme::surface2())
                    .border_1()
                    .border_color(theme::border())
                    .font_family(theme::FONT_MONO)
                    .text_size(px(12.))
                    .text_color(theme::text())
                    .child(icon("folder").size(px(15.)).text_color(theme::faint()))
                    .child(div().flex_1().min_w(px(0.)).child(input.clone())),
            )
            .child(
                btn_secondary("files-browse", Some("search"), t("浏览")).on_click(cx.listener(
                    |this, _, _, cx| {
                        let path = this
                            .focus
                            .as_ref()
                            .map(|f| f.files_input.read(cx).value())
                            .unwrap_or_else(|| "/".into());
                        this.load_container_files(path, cx);
                    },
                )),
            );

        let mut card = card_pad()
            .flex()
            .flex_col()
            .gap(px(11.))
            .w_full()
            .child(header)
            .child(browse);
        let has_error = error.is_some();
        if let Some(err) = error {
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .w_full()
                    .p(px(11.))
                    .rounded(px(10.))
                    .bg(theme::red_soft())
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::red())
                    .child(icon("triangle-alert").size(px(15.)).flex_none())
                    .child(div().flex_1().min_w(px(0.)).child(err))
                    .child(
                        btn_ghost_sm("files-retry", Some("rotate-cw"), t("重试")).on_click(
                            cx.listener(|this, _, _, cx| {
                                let path = this
                                    .focus
                                    .as_ref()
                                    .map(|f| f.files_input.read(cx).value())
                                    .unwrap_or_else(|| "/".into());
                                this.load_container_files(path, cx);
                            }),
                        ),
                    ),
            );
        }
        if loading && listing.is_empty() {
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(28.))
                    .text_size(px(12.5))
                    .text_color(theme::muted())
                    .child(
                        icon("loader-circle")
                            .size(px(16.))
                            .text_color(theme::accent()),
                    )
                    .child(t("正在读取目录列表…")),
            );
        } else if listing.is_empty() && !has_error {
            card = card.child(empty_state(
                "folder",
                theme::faint(),
                t("目录为空或尚未加载"),
                t("输入容器内路径后点击「浏览」查看文件列表"),
            ));
        } else if !listing.is_empty() {
            card = card.child(
                div()
                    .id("detail-files-scroll")
                    .w_full()
                    .max_h(px(560.))
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(code_block(listing, 11.0)),
            );
        }
        card.into_any_element()
    }

    fn render_detail_config(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(focus) = self.focus.as_ref() else {
            return div().into_any_element();
        };
        let raw = focus
            .detail
            .as_ref()
            .map(|d| d.raw.clone())
            .unwrap_or_default();
        let raw_copy = raw.clone();
        let config_scroll = focus.config_scroll.clone();
        let mut card = card_pad().flex().flex_col().gap(px(11.)).w_full().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text())
                                .child(t("容器配置")),
                        )
                        .child(pill("inspect JSON", theme::faint(), theme::surface2())),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .child(
                            btn_secondary_sm("config-refresh", Some("rotate-cw"), t("刷新"))
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.reload_focus_detail(cx)),
                                ),
                        )
                        .child(
                            btn_ghost_sm("config-copy", Some("copy"), t("复制 JSON")).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.copy_text(raw_copy.clone(), t("容器 Inspect JSON"), cx)
                                }),
                            ),
                        ),
                ),
        );
        if let Some(err) = &focus.detail_error {
            card = card.child(error_banner(err, cx, "config-retry"));
        }
        if raw.is_empty() {
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(28.))
                    .text_size(px(12.5))
                    .text_color(theme::muted())
                    .child(
                        icon("loader-circle")
                            .size(px(16.))
                            .text_color(theme::accent()),
                    )
                    .child(if focus.detail_loading {
                        t("正在读取容器 Inspect 数据…")
                    } else {
                        t("暂无配置数据，请点击刷新")
                    }),
            );
        } else {
            card = card.child(
                div()
                    .id("detail-config-scroll")
                    .w_full()
                    .max_h(px(580.))
                    .overflow_y_scroll()
                    .track_scroll(&config_scroll)
                    .child(code_block(raw, 11.0)),
            );
        }
        card.into_any_element()
    }
}
