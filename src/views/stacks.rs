use crate::app::*;
use crate::assets::icon;
use crate::backend::config as cfg;
use crate::backend::models::{Container, format_bytes};
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, div, px, relative};

pub(crate) struct StackGroup {
    pub name: String,
    pub containers: Vec<Container>,
    pub working_dir: String,
    pub config_files: String,
}

impl StackGroup {
    /// Locate an editable Compose file from engine labels, falling back to the
    /// file Whaler itself manages for this project.
    pub(crate) fn compose_file(&self) -> Option<std::path::PathBuf> {
        if let Some(path) = cfg::resolve_compose_file(&self.config_files, &self.working_dir) {
            return Some(path);
        }
        let managed = cfg::stack_file(&self.name);
        managed.is_file().then_some(managed)
    }
}

pub(crate) fn stack_names(containers: &[Container]) -> Vec<String> {
    let mut names: Vec<String> = containers
        .iter()
        .filter_map(|c| c.project().map(|p| p.to_string()))
        .collect();
    names.sort();
    names.dedup();
    names
}

pub(crate) fn build_stacks(containers: &[Container]) -> Vec<StackGroup> {
    let mut groups: std::collections::BTreeMap<String, Vec<Container>> =
        std::collections::BTreeMap::new();
    for c in containers {
        if let Some(project) = c.project() {
            groups
                .entry(project.to_string())
                .or_default()
                .push(c.clone());
        }
    }
    let mut out: Vec<StackGroup> = groups
        .into_iter()
        .map(|(name, mut cs)| {
            cs.sort_by(|a, b| {
                a.service()
                    .unwrap_or(&a.name)
                    .cmp(b.service().unwrap_or(&b.name))
                    .then_with(|| a.name.cmp(&b.name))
            });
            let working_dir = cs
                .iter()
                .find_map(|c| {
                    c.labels
                        .get("com.docker.compose.project.working_dir")
                        .or_else(|| c.labels.get("io.podman.compose.project.working_dir"))
                        .cloned()
                })
                .unwrap_or_default();
            let config_files = cs
                .iter()
                .find_map(|c| {
                    c.labels
                        .get("com.docker.compose.project.config_files")
                        .or_else(|| c.labels.get("io.podman.compose.project.config_files"))
                        .cloned()
                })
                .unwrap_or_default();
            StackGroup {
                name,
                containers: cs,
                working_dir,
                config_files,
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

impl Whaler {
    pub(crate) fn render_stacks(&self, cx: &mut Context<Self>) -> AnyElement {
        let all_stacks = build_stacks(&self.snapshot.containers);
        let q = self.query.trim().to_lowercase();
        let stacks: Vec<&StackGroup> = all_stacks
            .iter()
            .filter(|s| {
                if q.is_empty() {
                    return true;
                }
                let hay = format!(
                    "{} {} {}",
                    s.name,
                    s.working_dir,
                    s.containers
                        .iter()
                        .map(|c| format!("{} {} {}", c.name, c.service().unwrap_or(""), c.image))
                        .collect::<Vec<_>>()
                        .join(" ")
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
                    .child(tf!("自动识别到 {} 个 Compose 项目", all_stacks.len()))
                    .when(!q.is_empty(), |d| {
                        d.child(pill(
                            tf!("筛选出 {} 个", stacks.len()),
                            theme::accent(),
                            theme::accent_soft(),
                        ))
                    }),
            )
            .child(self.render_search_box(cx));

        let content: AnyElement = if all_stacks.is_empty() {
            card_pad()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.))
                .child(empty_state(
                    "boxes",
                    theme::purple(),
                    t("还没有发现 Compose 应用栈"),
                    t("使用 docker compose / podman compose 创建的容器会自动按项目分组显示在这里；也可以为任意容器添加 compose 项目标签"),
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .mb(px(14.))
                        .child(
                            btn_primary("stacks-empty-new", Some("plus"), t("部署应用栈"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_new_stack_modal(cx)
                                })),
                        )
                        .child(
                            btn_secondary("stacks-empty-templates", Some("package"), t("应用模板"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_templates_modal(cx)
                                })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(7.))
                        .w(px(560.))
                        .max_w(relative(1.0))
                        .mb(px(28.))
                        .child(section_label(t("手动为容器添加项目标签")))
                        .child(code_block(
                            "docker run -d --label com.docker.compose.project=myapp \\\n  --label com.docker.compose.service=web nginx:alpine",
                            11.0,
                        )),
                )
                .into_any_element()
        } else if stacks.is_empty() {
            card()
                .child(empty_state(
                    "search",
                    theme::faint(),
                    t("没有匹配的应用栈"),
                    t("尝试更换搜索关键字，或清空筛选条件"),
                ))
                .into_any_element()
        } else {
            let mut list = div().flex().flex_col().gap(px(12.)).w_full();
            for (si, stack) in stacks.iter().enumerate() {
                let total = stack.containers.len();
                let running = stack.containers.iter().filter(|c| c.is_running()).count();
                let all_running = total > 0 && running == total;
                let (state, state_text, color) = if all_running {
                    ("running", t("全部运行中"), theme::green())
                } else if running > 0 {
                    ("paused", t("部分运行"), theme::amber())
                } else {
                    ("exited", t("已停止"), theme::faint())
                };
                let frac = if total > 0 {
                    running as f32 / total as f32
                } else {
                    0.0
                };

                let ids_start: Vec<String> = stack
                    .containers
                    .iter()
                    .filter(|c| !c.is_running())
                    .map(|c| c.id.clone())
                    .collect();
                let ids_stop: Vec<String> = stack
                    .containers
                    .iter()
                    .filter(|c| c.is_running())
                    .map(|c| c.id.clone())
                    .collect();
                let ids_restart: Vec<String> =
                    stack.containers.iter().map(|c| c.id.clone()).collect();

                let mut buttons = div().flex().items_center().gap(px(7.)).flex_none();
                if !ids_start.is_empty() {
                    buttons = buttons.child(
                        btn_soft_sm(format!("stack-start-{si}"), Some("play"), t("启动全部"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.do_bulk_action(ids_start.clone(), "start", false, cx);
                            })),
                    );
                }
                if !ids_stop.is_empty() {
                    buttons = buttons.child(
                        btn_secondary_sm(format!("stack-stop-{si}"), Some("square"), t("停止全部"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.do_bulk_action(ids_stop.clone(), "stop", false, cx);
                            })),
                    );
                }
                buttons = buttons.child(
                    btn_secondary_sm(
                        format!("stack-restart-{si}"),
                        Some("rotate-cw"),
                        t("重启全部"),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.do_bulk_action(ids_restart.clone(), "restart", false, cx);
                    })),
                );
                let log_containers: Vec<(String, String)> = stack
                    .containers
                    .iter()
                    .map(|c| (c.id.clone(), c.name.clone()))
                    .collect();
                let log_name = stack.name.clone();
                let log_file = stack
                    .compose_file()
                    .map(|p| p.to_string_lossy().to_string());
                buttons = buttons.child(
                    btn_secondary_sm(
                        format!("stack-logs-{si}"),
                        Some("scroll-text"),
                        t("查看日志"),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_stack_logs_drawer(
                            log_name.clone(),
                            log_file.clone(),
                            log_containers.clone(),
                            cx,
                        );
                    })),
                );
                if let Some(file) = stack.compose_file() {
                    let name_edit = stack.name.clone();
                    let file_edit = file.clone();
                    buttons = buttons.child(
                        btn_secondary_sm(
                            format!("stack-edit-{si}"),
                            Some("file-text"),
                            t("更新配置"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_stack_edit_modal(name_edit.clone(), file_edit.clone(), cx);
                        })),
                    );
                    let name_down = stack.name.clone();
                    let file_str = file.to_string_lossy().to_string();
                    buttons = buttons.child(
                        btn_danger_ghost_sm(
                            format!("stack-down-{si}"),
                            Some("trash-2"),
                            t("停止并移除"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.ask_compose_down(name_down.clone(), file_str.clone(), cx);
                        })),
                    );
                }

                let header_left = div()
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .min_w(px(0.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .size(px(42.))
                            .rounded(px(12.))
                            .bg(theme::purple_soft())
                            .text_color(theme::purple())
                            .child(icon("boxes").size(px(21.))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .min_w(px(0.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .flex_wrap()
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .child(stack.name.clone()),
                                    )
                                    .child(state_pill(state, state_text))
                                    .child(pill(
                                        tf!("{}/{} 运行中", running, total),
                                        color,
                                        color.opacity(0.12),
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.))
                                    .text_size(px(11.))
                                    .text_color(theme::faint())
                                    .when(!stack.working_dir.is_empty(), |d| {
                                        d.child(icon("folder").size(px(12.)))
                                            .child(
                                                div()
                                                    .max_w(px(360.))
                                                    .truncate()
                                                    .font_family(theme::FONT_MONO)
                                                    .child(stack.working_dir.clone()),
                                            )
                                    })
                                    .when(!stack.config_files.is_empty(), |d| {
                                        d.child(dot(theme::faint(), 3.))
                                            .child(
                                                div()
                                                    .max_w(px(260.))
                                                    .truncate()
                                                    .font_family(theme::FONT_MONO)
                                                    .child(stack.config_files.clone()),
                                            )
                                    })
                                    .when(stack.working_dir.is_empty() && stack.config_files.is_empty(), |d| {
                                        d.child(t("通过 Compose 标签识别 · 工作目录与配置文件未在标签中提供"))
                                    }),
                            ),
                    );

                let mut card = card_pad()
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
                            .child(header_left)
                            .child(buttons),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(5.))
                            .rounded_full()
                            .bg(theme::surface2())
                            .child(
                                div()
                                    .w(relative(frac.clamp(0.0, 1.0)))
                                    .h_full()
                                    .rounded_full()
                                    .bg(color),
                            ),
                    );

                let mut rows = div().flex().flex_col().gap(px(2.));
                for (ci, c) in stack.containers.iter().enumerate() {
                    let stats = self.snapshot.stats_for(&c.id);
                    let cpu = stats
                        .filter(|_| c.is_running())
                        .map(|s| format!("{:.1}%", s.cpu_percent))
                        .unwrap_or_else(|| "—".into());
                    let mem = stats
                        .filter(|_| c.is_running())
                        .map(|s| format_bytes(s.mem_usage))
                        .unwrap_or_else(|| "—".into());
                    let open_id = c.id.clone();
                    rows = rows.child(
                        div()
                            .id(format!("stack-{si}-row-{ci}"))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .px(px(10.))
                            .py(px(8.))
                            .rounded(px(9.))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::surface2()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_container(open_id.clone(), ContainerTab::Overview, cx);
                            }))
                            .child(dot(theme::state_color(&c.state), 7.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .w(px(168.))
                                    .flex_none()
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .truncate()
                                            .child(
                                                c.service()
                                                    .map(|s| s.to_string())
                                                    .unwrap_or_else(|| c.name.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .font_family(theme::FONT_MONO)
                                            .text_size(px(10.))
                                            .text_color(theme::faint())
                                            .truncate()
                                            .child(c.name.clone()),
                                    ),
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
                                            .text_color(theme::muted())
                                            .truncate()
                                            .child(c.image.clone()),
                                    )
                                    .child(
                                        div()
                                            .font_family(theme::FONT_MONO)
                                            .text_size(px(10.))
                                            .text_color(theme::faint())
                                            .truncate()
                                            .child(c.short_id()),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(142.))
                                    .flex_none()
                                    .truncate()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(10.5))
                                    .text_color(if c.ports.iter().any(|p| p.public()) {
                                        theme::accent().opacity(0.86)
                                    } else {
                                        theme::faint()
                                    })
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
                                    .w(px(68.))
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
                                icon("chevron-right")
                                    .size(px(15.))
                                    .text_color(theme::faint()),
                            ),
                    );
                }
                card = card.child(rows);
                list = list.child(card);
            }
            list.into_any_element()
        };

        div()
            .id("stacks-page")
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
