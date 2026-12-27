use crate::app::*;
use crate::assets::icon;
use crate::backend::config as cfg;
use crate::backend::models::*;
use crate::backend::templates::app_templates;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use chrono::TimeZone;
use gpui::prelude::*;
use gpui::{
    AnyElement, ClipboardItem, Context, Div, Focusable, FontWeight, Rgba, Stateful, div, px,
    relative, transparent_black,
};

fn check_chip(
    id: impl Into<gpui::ElementId>,
    checked: bool,
    label: &'static str,
    icon_name: Option<&'static str>,
) -> Stateful<Div> {
    let mut b = div()
        .id(id)
        .flex()
        .items_center()
        .flex_none()
        .gap(px(7.))
        .h(px(32.))
        .px(px(10.))
        .rounded(px(8.))
        .cursor_pointer()
        .font_family(theme::FONT_SANS)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM);
    if checked {
        b = b
            .bg(theme::accent_soft())
            .text_color(theme::accent())
            .border_1()
            .border_color(theme::accent().opacity(0.45));
    } else {
        b = b
            .bg(theme::surface2())
            .text_color(theme::muted())
            .border_1()
            .border_color(theme::border())
            .hover(|s| s.border_color(theme::border_hi()).text_color(theme::text()));
    }
    let mark = if checked {
        icon("check")
            .size(px(13.))
            .text_color(theme::accent())
            .into_any_element()
    } else {
        div()
            .size(px(13.))
            .rounded(px(3.5))
            .border_1()
            .border_color(theme::border_hi())
            .into_any_element()
    };
    b = b.child(mark);
    if let Some(ic) = icon_name {
        b = b.child(icon(ic).size(px(14.)));
    }
    b.child(label)
}

fn modal_shell(
    title: impl Into<gpui::SharedString>,
    subtitle: impl Into<gpui::SharedString>,
    icon_name: &'static str,
    icon_color: Rgba,
    width: f32,
    body: AnyElement,
    footer: AnyElement,
    cx: &mut Context<Whaler>,
) -> AnyElement {
    let title: gpui::SharedString = title.into();
    let subtitle: gpui::SharedString = subtitle.into();
    let panel = div()
        .id("modal-panel")
        .flex()
        .flex_col()
        .w(px(width))
        .max_h(relative(0.92))
        .rounded(px(16.))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border_hi())
        .shadow_lg()
        .overflow_hidden()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .px(px(22.))
                .pt(px(20.))
                .pb(px(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .min_w(px(0.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .size(px(40.))
                                .rounded(px(12.))
                                .bg(icon_color.opacity(0.14))
                                .text_color(icon_color)
                                .child(icon(icon_name).size(px(20.))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .text_size(px(16.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text())
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(theme::muted())
                                        .child(subtitle),
                                ),
                        ),
                )
                .child(
                    icon_btn("modal-close", "x", theme::muted(), theme::text())
                        .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                ),
        )
        .child(
            div()
                .id("modal-body")
                .flex()
                .flex_col()
                .gap(px(14.))
                .px(px(22.))
                .pb(px(8.))
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .child(body),
        )
        .child(footer);

    div()
        .id("modal-overlay")
        .occlude()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::overlay())
        .p(px(24.))
        .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))
        .child(panel)
        .into_any_element()
}

fn modal_footer(
    cancel_id: &'static str,
    confirm_id: &'static str,
    confirm_label: impl Into<gpui::SharedString>,
    confirm_icon: Option<&'static str>,
    danger: bool,
    cx: &mut Context<Whaler>,
) -> AnyElement {
    let confirm_label = confirm_label.into();
    let mut confirm = if danger {
        btn_danger(confirm_id, confirm_icon, confirm_label)
    } else {
        btn_primary(confirm_id, confirm_icon, confirm_label)
    };
    confirm = confirm.on_click(cx.listener(|this, _, _, cx| this.submit_modal(cx)));
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(8.))
        .px(px(22.))
        .py(px(15.))
        .border_t_1()
        .border_color(theme::border())
        .child(
            btn_ghost(cancel_id, None, t("取消"))
                .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
        )
        .child(confirm)
        .into_any_element()
}

impl Whaler {
    pub(crate) fn render_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let modal = self.modal.clone();
        match modal {
            Modal::None => div().into_any_element(),
            Modal::Palette(p) => self.render_palette_overlay(p.input, p.selected, cx),
            Modal::Run(m) => self.render_run_modal(m, cx),
            Modal::Pull(m) => self.render_pull_modal(m, cx),
            Modal::CreateVolume(m) => self.render_create_volume_modal(m, cx),
            Modal::CreateNetwork(m) => self.render_create_network_modal(m, cx),
            Modal::CreatePod(m) => self.render_create_pod_modal(m, cx),
            Modal::AddProfile(m) => self.render_add_profile_modal(m, cx),
            Modal::Rename(m) => self.render_rename_modal(m, cx),
            Modal::TagImage(m) => self.render_tag_modal(m, cx),
            Modal::BuildImage(m) => self.render_build_image_modal(m, cx),
            Modal::PushImage(m) => self.render_push_image_modal(m, cx),
            Modal::SaveImage(m) => self.render_save_image_modal(m, cx),
            Modal::LoadImage(m) => self.render_load_image_modal(m, cx),
            Modal::RegistryAuth(m) => self.render_registry_auth_modal(m, cx),
            Modal::StackDeploy(m) => self.render_stack_deploy_modal(m, cx),
            Modal::Templates(_) => self.render_templates_modal(cx),
            Modal::VolumeBackup(m) => self.render_volume_backup_modal(m, cx),
            Modal::ContainerCopy(m) => self.render_container_copy_modal(m, cx),
            Modal::ImageSearch(m) => self.render_image_search_modal(m, cx),
            Modal::UpdateContainer(m) => self.render_update_container_modal(m, cx),
            Modal::CommitContainer(m) => self.render_commit_container_modal(m, cx),
            Modal::ExportContainer(m) => self.render_export_container_modal(m, cx),
            Modal::Confirm(m) => self.render_confirm_modal(m, cx),
        }
    }

    fn render_palette_overlay(
        &self,
        input: gpui::Entity<crate::input::TextInput>,
        selected: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let items = self.palette_filtered(cx);
        let selected = selected.min(items.len().saturating_sub(1));
        let mut list = div()
            .id("palette-list")
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(6.))
            .max_h(px(470.))
            .overflow_y_scroll();
        if items.is_empty() {
            list = list.child(empty_state(
                "search",
                theme::faint(),
                t("没有匹配的命令"),
                t("试试「容器」「镜像」「清理」「设置」等关键词"),
            ));
        } else {
            for (idx, it) in items.iter().enumerate() {
                let is_sel = idx == selected;
                let mut row = div()
                    .id(format!("palette-item-{idx}"))
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(10.))
                    .cursor_pointer()
                    .border_1();
                if is_sel {
                    row = row.bg(theme::surface3()).border_color(theme::border_hi());
                } else {
                    row = row
                        .border_color(transparent_black())
                        .hover(|s| s.bg(theme::surface2()));
                }
                row = row
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .size(px(30.))
                            .rounded(px(8.))
                            .bg(if is_sel {
                                theme::accent_soft()
                            } else {
                                theme::surface2()
                            })
                            .text_color(if is_sel {
                                theme::accent()
                            } else {
                                theme::muted()
                            })
                            .child(icon(it.icon).size(px(16.))),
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
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if is_sel {
                                        theme::text()
                                    } else {
                                        theme::text().opacity(0.92)
                                    })
                                    .truncate()
                                    .child(it.title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(theme::faint())
                                    .truncate()
                                    .child(it.subtitle),
                            ),
                    )
                    .child(pill(it.category, theme::faint(), theme::surface2()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Modal::Palette(p) = &mut this.modal {
                            p.selected = idx;
                        }
                        this.palette_execute(cx);
                    }));
                list = list.child(row);
            }
        }

        let search_row = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(16.))
            .h(px(54.))
            .border_b_1()
            .border_color(theme::border())
            .text_color(theme::text())
            .text_size(px(15.))
            .child(icon("search").size(px(18.)).text_color(theme::accent()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .child(input),
            )
            .child(kbd("ESC"));

        let panel = div()
            .id("palette-panel")
            .flex()
            .flex_col()
            .w(px(640.))
            .rounded(px(16.))
            .bg(theme::surface())
            .border_1()
            .border_color(theme::border_hi())
            .shadow_lg()
            .overflow_hidden()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(search_row)
            .child(list)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(16.))
                    .py(px(10.))
                    .border_t_1()
                    .border_color(theme::border())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(11.))
                            .text_color(theme::faint())
                            .child(kbd("↑"))
                            .child(kbd("↓"))
                            .child(t("选择"))
                            .child(div().w(px(6.)).h(px(0.)))
                            .child(kbd("↵"))
                            .child(t("执行")),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::faint())
                            .child(t("Whaler 命令面板")),
                    ),
            );

        div()
            .id("palette-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            .bg(theme::overlay())
            .pt(px(96.))
            .px(px(24.))
            .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))
            .child(panel)
            .into_any_element()
    }

    fn render_run_modal(&self, m: RunModal, cx: &mut Context<Self>) -> AnyElement {
        let profile = self
            .config
            .active()
            .cloned()
            .unwrap_or_else(|| Profile::local(EngineKind::Docker));
        let spec = m.spec(cx);
        let preview = spec.preview(&profile);

        let image = m.image.clone();
        let name = m.name.clone();
        let ports = m.ports.clone();
        let env = m.env.clone();
        let volumes = m.volumes.clone();
        let command = m.command.clone();
        let network = m.network.clone();
        let workdir = m.workdir.clone();
        let memory = m.memory.clone();
        let cpus = m.cpus.clone();
        let pod = m.pod.clone();
        let template_name = m.template_name.clone();
        let restart = m.restart.clone();
        let privileged = m.privileged;
        let auto_remove = m.auto_remove;
        let publish_all = m.publish_all;
        let create_only = m.create_only;
        let save_template = m.save_template;

        let row1 = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .w_full()
            .child(
                labeled_field(
                    t("目标镜像"),
                    true,
                    Some(t("必填 · 本地不存在时自动拉取")),
                    input_box(&image, false, 38.),
                )
                .flex_1()
                .min_w(px(0.)),
            )
            .child(
                labeled_field(
                    t("容器名称"),
                    false,
                    Some(t("留空自动生成")),
                    input_box(&name, false, 38.),
                )
                .flex_1()
                .min_w(px(0.)),
            );
        let row2 = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .w_full()
            .child(
                labeled_field(
                    t("端口映射"),
                    false,
                    Some(t("逗号分隔 · 宿主机:容器")),
                    input_box(&ports, true, 38.),
                )
                .flex_1()
                .min_w(px(0.)),
            )
            .child(
                labeled_field(
                    t("环境变量"),
                    false,
                    Some(t("逗号分隔 · KEY=VALUE")),
                    input_box(&env, true, 38.),
                )
                .flex_1()
                .min_w(px(0.)),
            );
        let row3 = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .w_full()
            .child(
                labeled_field(
                    t("数据卷挂载"),
                    false,
                    Some(t("源:目标[:ro]")),
                    input_box(&volumes, true, 38.),
                )
                .flex_1()
                .min_w(px(0.)),
            )
            .child(
                labeled_field(
                    t("启动命令"),
                    false,
                    Some(t("覆盖镜像 CMD")),
                    input_box(&command, true, 38.),
                )
                .flex_1()
                .min_w(px(0.)),
            );
        let row4 = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .w_full()
            .child(
                labeled_field(t("目标网络"), false, None, input_box(&network, false, 38.))
                    .flex_1()
                    .min_w(px(0.)),
            )
            .child(
                labeled_field(t("工作目录"), false, None, input_box(&workdir, false, 38.))
                    .w(px(120.))
                    .flex_none(),
            )
            .child(
                labeled_field(t("内存限制"), false, None, input_box(&memory, false, 38.))
                    .w(px(96.))
                    .flex_none(),
            )
            .child(
                labeled_field(t("CPU 限制"), false, None, input_box(&cpus, false, 38.))
                    .w(px(82.))
                    .flex_none(),
            );

        // Restart policy chips
        let mut restart_row = div().flex().items_center().gap(px(7.)).flex_wrap();
        for opt in ["unless-stopped", "always", "on-failure", "no"] {
            let selected = restart == opt;
            let mut chip = div()
                .id(format!("run-restart-{opt}"))
                .flex()
                .items_center()
                .h(px(30.))
                .px(px(10.))
                .rounded(px(8.))
                .cursor_pointer()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .border_1();
            if selected {
                chip = chip
                    .bg(theme::accent_soft())
                    .text_color(theme::accent())
                    .border_color(theme::accent().opacity(0.45));
            } else {
                chip = chip
                    .bg(theme::surface2())
                    .text_color(theme::muted())
                    .border_color(theme::border())
                    .hover(|s| s.border_color(theme::border_hi()).text_color(theme::text()));
            }
            let opt_owned = opt.to_string();
            chip = chip.child(opt).on_click(cx.listener(move |this, _, _, cx| {
                if let Modal::Run(m) = &mut this.modal {
                    m.restart = opt_owned.clone();
                    cx.notify();
                }
            }));
            restart_row = restart_row.child(chip);
        }

        let toggles = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .flex_wrap()
            .child(
                check_chip(
                    "run-toggle-privileged",
                    privileged,
                    t("特权模式"),
                    Some("shield-alert"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Modal::Run(m) = &mut this.modal {
                        m.privileged = !m.privileged;
                        cx.notify();
                    }
                })),
            )
            .child(
                check_chip(
                    "run-toggle-rm",
                    auto_remove,
                    t("退出后自动删除"),
                    Some("trash-2"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Modal::Run(m) = &mut this.modal {
                        m.auto_remove = !m.auto_remove;
                        cx.notify();
                    }
                })),
            )
            .child(
                check_chip(
                    "run-toggle-publish-all",
                    publish_all,
                    t("发布所有暴露端口"),
                    Some("network"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Modal::Run(m) = &mut this.modal {
                        m.publish_all = !m.publish_all;
                        cx.notify();
                    }
                })),
            )
            .child(
                check_chip(
                    "run-toggle-create-only",
                    create_only,
                    t("仅创建不启动"),
                    Some("package"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Modal::Run(m) = &mut this.modal {
                        m.create_only = !m.create_only;
                        cx.notify();
                    }
                })),
            );

        let mut template_row = div().flex().items_center().gap(px(10.)).w_full().child(
            check_chip(
                "run-toggle-save",
                save_template,
                t("保存为启动模板"),
                Some("rocket"),
            )
            .on_click(cx.listener(|this, _, window, cx| {
                if let Modal::Run(m) = &mut this.modal {
                    m.save_template = !m.save_template;
                    cx.notify();
                }
                let _ = window;
                cx.notify();
            })),
        );
        if save_template {
            template_row = template_row.child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .max_w(px(260.))
                    .child(input_box(&template_name, false, 34.)),
            );
        }

        let preview_row = div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::muted())
                    .child(icon("terminal").size(px(14.)).text_color(theme::faint()))
                    .child(t("命令预览")),
            )
            .child(
                btn_ghost_sm("run-copy-preview", Some("copy"), t("复制命令")).on_click(
                    cx.listener(move |this, _, _, cx| {
                        let profile = this
                            .config
                            .active()
                            .cloned()
                            .unwrap_or_else(|| Profile::local(EngineKind::Docker));
                        if let Modal::Run(m) = &this.modal {
                            let text = m.spec(cx).preview(&profile);
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                            this.toast(
                                ToastKind::Info,
                                t("已复制命令"),
                                t("可在终端中直接执行"),
                                cx,
                            );
                        }
                    }),
                ),
            );

        let body = div()
            .flex()
            .flex_col()
            .gap(px(13.))
            .w_full()
            .child(row1)
            .child(row2)
            .child(row3)
            .child(row4)
            .when(profile.kind.supports_pods(), |d| {
                d.child(labeled_field(
                    t("加入 Pod"),
                    false,
                    Some(t("Podman 专属 · 留空则不加入 Pod")),
                    input_box(&pod, false, 38.),
                ))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .w_full()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::muted())
                            .child(t("重启策略")),
                    )
                    .child(restart_row),
            )
            .child(toggles)
            .child(template_row)
            .child(preview_row)
            .child(code_block(preview, 11.5))
            .into_any_element();

        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .px(px(22.))
            .py(px(15.))
            .border_t_1()
            .border_color(theme::border())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(11.))
                    .text_color(theme::faint())
                    .child(icon("info").size(px(13.)))
                    .child(tf!("Enter 快速启动 · 引擎 {}", profile.kind.display())),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        btn_ghost("run-cancel", None, t("取消"))
                            .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    )
                    .child(
                        btn_primary(
                            "run-submit",
                            Some(if create_only { "plus" } else { "play" }),
                            if create_only {
                                t("创建容器")
                            } else {
                                t("启动容器")
                            },
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.submit_modal(cx))),
                    ),
            )
            .into_any_element();

        modal_shell(
            t("运行新容器"),
            t("从镜像创建并启动容器，支持 Docker 与 Podman 双引擎"),
            "rocket",
            theme::accent(),
            780.,
            body,
            footer,
            cx,
        )
    }

    fn render_pull_modal(&self, m: PullModal, cx: &mut Context<Self>) -> AnyElement {
        let input = m.reference.clone();
        let mut chips = div().flex().items_center().gap(px(6.)).flex_wrap();
        for (i, sug) in [
            "nginx:alpine",
            "redis:7-alpine",
            "postgres:16-alpine",
            "ubuntu:24.04",
            "ghcr.io/dockur/windows:5.07",
        ]
        .iter()
        .enumerate()
        {
            let entity = input.clone();
            let value = sug.to_string();
            chips = chips.child(
                btn_secondary_sm(format!("pull-suggest-{i}"), None, *sug).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let _ =
                            entity.update(cx, |inp, cx| inp.set_value_silent(value.clone(), cx));
                        if let Modal::Pull(p) = &this.modal {
                            this.pending_focus = Some(p.reference.read(cx).focus_handle(cx));
                        }
                        cx.notify();
                    },
                )),
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .gap(px(13.))
            .w_full()
            .child(
                labeled_field(
                    t("镜像引用"),
                    true,
                    Some(t("自动识别 Docker Hub / GHCR / Quay 等仓库")),
                    input_box(&input, true, 40.),
                ),
            )
            .child(chips)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .p(px(11.))
                    .rounded(px(10.))
                    .bg(theme::blue_soft())
                    .text_color(theme::blue())
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .child(icon("info").size(px(14.)).mt(px(2.)).text_color(theme::blue()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(t("拉取完成后会自动出现在镜像列表，并显示在更新雷达中。私有仓库请先点击镜像页的「仓库登录」完成认证。")),
                    ),
            )
            .into_any_element();
        let footer = modal_footer(
            "pull-cancel",
            "pull-submit",
            t("开始拉取"),
            Some("download"),
            false,
            cx,
        );
        modal_shell(
            t("拉取镜像"),
            t("从远程仓库下载镜像到当前引擎"),
            "download",
            theme::blue(),
            540.,
            body,
            footer,
            cx,
        )
    }

    fn render_create_volume_modal(
        &self,
        m: CreateVolumeModal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(13.))
            .w_full()
            .child(labeled_field(
                t("数据卷名称"),
                true,
                Some(t("字母、数字、下划线与连字符")),
                input_box(&m.name, true, 38.),
            ))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(
                        labeled_field(
                            t("驱动"),
                            false,
                            Some(t("默认 local")),
                            input_box(&m.driver, false, 38.),
                        )
                        .flex_1(),
                    )
                    .child(
                        labeled_field(
                            t("标签"),
                            false,
                            Some(t("k=v，逗号分隔")),
                            input_box(&m.labels, true, 38.),
                        )
                        .flex_1(),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child(t(
                        "命名数据卷由引擎管理，生命周期独立于容器，适合持久化数据库与上传文件。",
                    )),
            )
            .into_any_element();
        let footer = modal_footer(
            "vol-cancel",
            "vol-submit",
            t("创建数据卷"),
            Some("plus"),
            false,
            cx,
        );
        modal_shell(
            t("新建数据卷"),
            t("创建一个可供容器挂载的持久化数据卷"),
            "database",
            theme::purple(),
            540.,
            body,
            footer,
            cx,
        )
    }

    fn render_create_network_modal(
        &self,
        m: CreateNetworkModal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let driver = m.driver.clone();
        let internal = m.internal;
        let mut drivers = div().flex().items_center().gap(px(7.));
        for opt in ["bridge", "overlay", "macvlan"] {
            drivers = drivers.child(
                check_chip(format!("net-driver-{opt}"), driver == opt, opt, None).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if let Modal::CreateNetwork(m) = &mut this.modal {
                            m.driver = opt.to_string();
                            cx.notify();
                        }
                    }),
                ),
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .gap(px(13.))
            .w_full()
            .child(labeled_field(
                t("网络名称"),
                true,
                Some(t("例如 web-net")),
                input_box(&m.name, true, 38.),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::muted())
                            .child(t("驱动")),
                    )
                    .child(drivers),
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(
                        labeled_field(
                            t("子网"),
                            false,
                            Some(t("可选 · CIDR")),
                            input_box(&m.subnet, true, 38.),
                        )
                        .flex_1(),
                    )
                    .child(
                        labeled_field(
                            t("网关"),
                            false,
                            Some(t("可选")),
                            input_box(&m.gateway, true, 38.),
                        )
                        .flex_1(),
                    ),
            )
            .child(
                check_chip(
                    "net-internal",
                    internal,
                    t("内部网络（禁止访问外部网络）"),
                    Some("lock"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Modal::CreateNetwork(m) = &mut this.modal {
                        m.internal = !m.internal;
                        cx.notify();
                    }
                })),
            )
            .into_any_element();
        let footer = modal_footer(
            "net-cancel",
            "net-submit",
            t("创建网络"),
            Some("plus"),
            false,
            cx,
        );
        modal_shell(
            t("新建网络"),
            t("创建自定义容器网络并可选配置子网与网关"),
            "network",
            theme::amber(),
            560.,
            body,
            footer,
            cx,
        )
    }

    fn render_create_pod_modal(&self, m: CreatePodModal, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(13.))
            .w_full()
            .child(
                labeled_field(t("Pod 名称"), true, Some(t("Podman 专属资源")), input_box(&m.name, true, 38.)),
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(
                        labeled_field(t("发布端口"), false, Some(t("逗号分隔 · 宿主机:容器")), input_box(&m.ports, true, 38.))
                            .flex_1(),
                    )
                    .child(
                        labeled_field(t("共享命名空间"), false, Some(t("留空使用默认值")), input_box(&m.share, true, 38.))
                            .flex_1(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .p(px(11.))
                    .rounded(px(10.))
                    .bg(theme::purple_soft())
                    .text_color(theme::purple())
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .child(icon("info").size(px(14.)).mt(px(2.)).text_color(theme::purple()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(t("Pod 内的容器共享网络命名空间，可通过 localhost 互相访问；之后创建的容器可用 --pod 加入此 Pod。")),
                    ),
            )
            .into_any_element();
        let footer = modal_footer(
            "pod-cancel",
            "pod-submit",
            t("创建 Pod"),
            Some("plus"),
            false,
            cx,
        );
        modal_shell(
            t("创建 Pod"),
            t("Podman 专属：创建共享命名空间的容器组"),
            "component",
            theme::purple(),
            560.,
            body,
            footer,
            cx,
        )
    }

    fn render_add_profile_modal(&self, m: AddProfileModal, cx: &mut Context<Self>) -> AnyElement {
        let kind = m.kind;
        let mut kinds = div().flex().items_center().gap(px(8.));
        for k in [EngineKind::Docker, EngineKind::Podman] {
            let selected = kind == k;
            let mut b = div()
                .id(format!("profile-kind-{}", k.display()))
                .flex()
                .items_center()
                .gap(px(9.))
                .flex_1()
                .p(px(9.))
                .rounded(px(10.))
                .cursor_pointer()
                .border_1();
            if selected {
                b = b
                    .bg(theme::surface3())
                    .border_color(theme::engine_color(k).opacity(0.55));
            } else {
                b = b
                    .bg(theme::surface2())
                    .border_color(theme::border())
                    .hover(|s| s.border_color(theme::border_hi()));
            }
            b = b.child(kind_tile(k, 30.)).child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(k.display()),
                    )
                    .child(div().text_size(px(10.5)).text_color(theme::faint()).child(
                        if k == EngineKind::Docker {
                            t("docker CLI · 支持 Compose")
                        } else {
                            t("podman CLI · 支持 Pod")
                        },
                    )),
            );
            if selected {
                b = b.child(
                    icon("check")
                        .size(px(15.))
                        .text_color(theme::engine_color(k)),
                );
            }
            b = b.on_click(cx.listener(move |this, _, _, cx| {
                if let Modal::AddProfile(p) = &mut this.modal {
                    p.kind = k;
                    cx.notify();
                }
            }));
            kinds = kinds.child(b);
        }
        let body = div()
            .flex()
            .flex_col()
            .gap(px(13.))
            .w_full()
            .child(kinds)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(
                        labeled_field(
                            t("连接名称"),
                            false,
                            Some(t("用于区分多个引擎")),
                            input_box(&m.name, false, 38.),
                        )
                        .flex_1(),
                    )
                    .child(
                        labeled_field(
                            t("可执行文件"),
                            false,
                            Some(t("留空使用默认命令")),
                            input_box(&m.binary, true, 38.),
                        )
                        .flex_1(),
                    ),
            )
            .child(labeled_field(
                t("全局参数"),
                false,
                Some(t("插入到子命令之前")),
                input_box(&m.args, true, 38.),
            ))
            .child(theme_help_box(&[
                (
                    t("远程 Docker"),
                    t("二进制 docker，参数 --context prod 或 --host ssh://user@host"),
                ),
                (
                    t("远程 Podman"),
                    t("二进制 podman，参数 --remote --url ssh://user@host 或 --connection prod"),
                ),
                ("Windows", t("自定义 docker.exe / podman.exe 的完整路径")),
            ]))
            .into_any_element();
        let footer = modal_footer(
            "profile-cancel",
            "profile-submit",
            t("添加并切换"),
            Some("plus"),
            false,
            cx,
        );
        modal_shell(
            t("添加引擎连接"),
            t("接入本地或远程 Docker / Podman 引擎"),
            "server",
            theme::accent(),
            600.,
            body,
            footer,
            cx,
        )
    }

    fn render_rename_modal(&self, m: RenameModal, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(labeled_field(
                t("新的容器名称"),
                true,
                Some(t("仅允许字母、数字、_ . -")),
                input_box(&m.name, false, 38.),
            ))
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(theme::faint())
                    .child(t(
                        "重命名不会中断容器运行，但依赖旧名称的脚本与网络别名需要同步更新。",
                    )),
            )
            .into_any_element();
        let footer = modal_footer(
            "rename-cancel",
            "rename-submit",
            t("重命名"),
            Some("check"),
            false,
            cx,
        );
        modal_shell(
            t("重命名容器"),
            t("为容器设置一个更易识别的名称"),
            "file-text",
            theme::blue(),
            500.,
            body,
            footer,
            cx,
        )
    }

    fn render_tag_modal(&self, m: TagImageModal, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(9.))
                    .bg(theme::surface2())
                    .text_size(px(11.5))
                    .text_color(theme::muted())
                    .child(icon("layers").size(px(14.)).text_color(theme::faint()))
                    .child(t("源镜像"))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .font_family(theme::FONT_MONO)
                            .text_color(theme::text())
                            .child(m.source.clone()),
                    ),
            )
            .child(labeled_field(
                t("新的镜像标签"),
                true,
                Some(t("仓库/名称:标签")),
                input_box(&m.target, true, 38.),
            ))
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child(t(
                        "为同一镜像创建额外引用，常用于推送前标记版本号，例如 myapp:v1.2.0。",
                    )),
            )
            .into_any_element();
        let footer = modal_footer(
            "tag-cancel",
            "tag-submit",
            t("创建标签"),
            Some("tag"),
            false,
            cx,
        );
        modal_shell(
            t("标记镜像"),
            t("为镜像创建新的仓库 / 标签引用"),
            "tag",
            theme::cyan(),
            500.,
            body,
            footer,
            cx,
        )
    }

    fn render_update_container_modal(
        &self,
        m: UpdateContainerModal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut restart_row = div().flex().items_center().gap(px(7.)).flex_wrap();
        let restart = m.restart.clone();
        for (val, label) in [
            ("", t("保持不变")),
            ("no", "no"),
            ("on-failure", "on-failure"),
            ("always", "always"),
            ("unless-stopped", "unless-stopped"),
        ] {
            let selected = restart == val;
            let mut chip = div()
                .id(format!(
                    "update-restart-{}",
                    if val.is_empty() { "keep" } else { val }
                ))
                .flex()
                .items_center()
                .h(px(30.))
                .px(px(10.))
                .rounded(px(8.))
                .cursor_pointer()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .border_1();
            if selected {
                chip = chip
                    .bg(theme::accent_soft())
                    .text_color(theme::accent())
                    .border_color(theme::accent().opacity(0.45));
            } else {
                chip = chip
                    .bg(theme::surface2())
                    .text_color(theme::muted())
                    .border_color(theme::border())
                    .hover(|s| s.border_color(theme::border_hi()).text_color(theme::text()));
            }
            let value = val.to_string();
            chip = chip
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Modal::UpdateContainer(m) = &mut this.modal {
                        m.restart = value.clone();
                        cx.notify();
                    }
                }));
            restart_row = restart_row.child(chip);
        }
        let mut body = div().flex().flex_col().gap(px(12.)).w_full().child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .p(px(10.))
                .rounded(px(9.))
                .bg(theme::surface2())
                .text_size(px(11.5))
                .text_color(theme::muted())
                .child(icon("container").size(px(14.)).text_color(theme::faint()))
                .child(t("目标容器"))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .font_family(theme::FONT_MONO)
                        .text_color(theme::text())
                        .child(m.name.clone()),
                ),
        );
        if !m.current.is_empty() {
            body = body.child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::muted())
                    .child(m.current.clone()),
            );
        }
        body = body
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(
                        labeled_field(
                            t("内存限制"),
                            false,
                            Some(t("--memory")),
                            input_box(&m.memory, false, 38.),
                        )
                        .flex_1(),
                    )
                    .child(
                        labeled_field(
                            t("CPU 限制"),
                            false,
                            Some(t("--cpus")),
                            input_box(&m.cpus, false, 38.),
                        )
                        .flex_1(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::muted())
                            .child(t("重启策略")),
                    )
                    .child(restart_row),
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .p(px(11.))
                    .rounded(px(10.))
                    .bg(theme::blue_soft())
                    .text_color(theme::blue())
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .child(icon("info").size(px(14.)).mt(px(2.)).text_color(theme::blue()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(t(
                                "使用引擎 update 命令调整现有容器：留空的字段保持不变。降低内存限额可能受宿主机与内核配置限制，部分引擎可能需要重启容器后生效。",
                            )),
                    ),
            );
        let footer = modal_footer(
            "update-cancel",
            "update-submit",
            t("应用更新"),
            Some("check"),
            false,
            cx,
        );
        modal_shell(
            t("调整容器资源"),
            t("更新容器的内存、CPU 限额与重启策略"),
            "cpu",
            theme::amber(),
            560.,
            body.into_any_element(),
            footer,
            cx,
        )
    }

    fn render_image_search_modal(&self, m: ImageSearchModal, cx: &mut Context<Self>) -> AnyElement {
        let query = m.query.clone();
        let loading = m.loading;
        let error = m.error.clone();
        let searched = m.searched;
        let results = m.results.clone();

        let search_row = div()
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
                    .h(px(40.))
                    .px(px(11.))
                    .rounded(px(9.))
                    .bg(theme::surface2())
                    .border_1()
                    .border_color(theme::border())
                    .font_family(theme::FONT_MONO)
                    .text_size(px(12.))
                    .text_color(theme::text())
                    .child(icon("search").size(px(15.)).text_color(theme::faint()))
                    .child(div().flex_1().min_w(px(0.)).child(query)),
            )
            .child(
                btn_secondary("image-search-submit", Some("search"), t("搜索"))
                    .on_click(cx.listener(|this, _, _, cx| this.search_images(cx))),
            );

        let mut content = div().flex().flex_col().gap(px(9.)).w_full();
        let has_error = error.is_some();
        if let Some(err) = error {
            content = content.child(error_box(&err));
        }
        if loading {
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .py(px(32.))
                    .text_size(px(12.5))
                    .text_color(theme::muted())
                    .child(
                        icon("loader-circle")
                            .size(px(16.))
                            .text_color(theme::accent()),
                    )
                    .child(t("正在搜索远程镜像仓库…")),
            );
        } else if searched && results.is_empty() && !has_error {
            content = content.child(empty_state(
                "search",
                theme::faint(),
                t("没有找到匹配的镜像"),
                t("尝试更换关键词，或确认当前网络可以访问镜像仓库"),
            ));
        } else if !results.is_empty() {
            let mut list = div()
                .id("image-search-results")
                .flex()
                .flex_col()
                .gap(px(4.))
                .max_h(px(420.))
                .overflow_y_scroll();
            for (i, r) in results.iter().enumerate() {
                let pull_name = r.name.clone();
                let mut tags = div().flex().items_center().gap(px(5.)).flex_none();
                if r.official {
                    tags = tags.child(pill(t("官方"), theme::blue(), theme::blue_soft()));
                }
                if r.automated {
                    tags = tags.child(pill(t("自动化"), theme::faint(), theme::surface2()));
                }
                if !r.stars.is_empty() && r.stars != "0" {
                    tags = tags.child(pill(
                        format!("★ {}", r.stars),
                        theme::amber(),
                        theme::amber_soft(),
                    ));
                }
                list = list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .px(px(10.))
                        .py(px(8.))
                        .rounded(px(10.))
                        .bg(theme::surface2().opacity(0.6))
                        .border_1()
                        .border_color(theme::border())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .size(px(32.))
                                .rounded(px(9.))
                                .bg(theme::blue_soft())
                                .text_color(theme::blue())
                                .child(icon("layers").size(px(16.))),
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
                                        .flex_wrap()
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_family(theme::FONT_MONO)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::text())
                                                .truncate()
                                                .child(r.name.clone()),
                                        )
                                        .child(tags),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(theme::muted())
                                        .truncate()
                                        .child(if r.description.is_empty() {
                                            "—".to_string()
                                        } else {
                                            r.description.clone()
                                        }),
                                ),
                        )
                        .child(
                            btn_soft_sm(format!("search-pull-{i}"), Some("download"), t("拉取"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_pull_modal(Some(&pull_name), cx);
                                })),
                        ),
                );
            }
            content = content.child(list);
        }

        let body = div()
            .flex()
            .flex_col()
            .gap(px(11.))
            .w_full()
            .child(search_row)
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(17.))
                    .text_color(theme::faint())
                    .child(t(
                        "结果来自当前引擎的 search 命令；点击「拉取」会打开拉取确认并填入镜像名称。私有仓库请先用「仓库登录」登录。",
                    )),
            )
            .child(content)
            .into_any_element();
        let footer = div()
            .flex()
            .items_center()
            .justify_end()
            .px(px(22.))
            .py(px(15.))
            .border_t_1()
            .border_color(theme::border())
            .child(
                btn_ghost("image-search-close", None, t("关闭"))
                    .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
            )
            .into_any_element();
        modal_shell(
            t("搜索镜像"),
            t("在当前引擎配置的镜像仓库中搜索可用镜像"),
            "search",
            theme::blue(),
            760.,
            body,
            footer,
            cx,
        )
    }

    fn render_container_copy_modal(
        &self,
        m: ContainerCopyModal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let to_container = m.to_container;
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(9.))
                    .bg(theme::surface2())
                    .text_size(px(11.5))
                    .text_color(theme::muted())
                    .child(icon("container").size(px(14.)).text_color(theme::faint()))
                    .child(t("目标容器"))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .font_family(theme::FONT_MONO)
                            .text_color(theme::text())
                            .child(m.name.clone()),
                    ),
            )
            .child(labeled_field(
                t("容器内路径"),
                true,
                Some(t("文件或目录")),
                input_box(&m.container_path, true, 38.),
            ))
            .child(labeled_field(
                if to_container {
                    t("宿主机源路径")
                } else {
                    t("宿主机目标路径")
                },
                true,
                Some(t("宿主机上的文件或目录")),
                input_box(&m.host_path, true, 38.),
            ))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .p(px(11.))
                    .rounded(px(10.))
                    .bg(theme::blue_soft())
                    .text_color(theme::blue())
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .child(icon("info").size(px(14.)).mt(px(2.)).text_color(theme::blue()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(if to_container {
                                t(
                                    "使用引擎 cp 命令把宿主机文件或目录复制到容器内；上传到目录时，容器内目标目录必须已存在，容器可以处于停止状态。",
                                )
                            } else {
                                t(
                                    "使用引擎 cp 命令把容器内文件或目录复制到宿主机；目录会递归复制，容器可以处于停止状态，归档不会包含挂载卷中的数据。",
                                )
                            }),
                    ),
            )
            .into_any_element();
        let footer = modal_footer(
            "copy-cancel",
            "copy-submit",
            if to_container {
                t("开始上传")
            } else {
                t("开始下载")
            },
            Some(if to_container { "upload" } else { "download" }),
            false,
            cx,
        );
        modal_shell(
            if to_container {
                t("上传文件到容器")
            } else {
                t("从容器下载文件")
            },
            t("通过 docker cp / podman cp 在宿主机与容器之间复制文件"),
            "folder",
            theme::blue(),
            580.,
            body,
            footer,
            cx,
        )
    }

    fn render_volume_backup_modal(
        &self,
        m: VolumeBackupModal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let restore = m.restore;
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(9.))
                    .bg(theme::surface2())
                    .text_size(px(11.5))
                    .text_color(theme::muted())
                    .child(icon("database").size(px(14.)).text_color(theme::faint()))
                    .child(t("目标数据卷"))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .font_family(theme::FONT_MONO)
                            .text_color(theme::text())
                            .child(m.volume.clone()),
                    ),
            )
            .child(labeled_field(
                if restore {
                    t("归档文件路径")
                } else {
                    t("备份归档路径")
                },
                true,
                Some(t("宿主机的绝对路径 · .tar.gz")),
                input_box(&m.path, true, 38.),
            ))
            .child(labeled_field(
                t("辅助镜像"),
                false,
                Some(t("用于执行 tar 的临时容器镜像")),
                input_box(&m.helper, true, 38.),
            ))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .p(px(11.))
                    .rounded(px(10.))
                    .bg(if restore {
                        theme::red_soft()
                    } else {
                        theme::purple_soft()
                    })
                    .text_color(if restore { theme::red() } else { theme::purple() })
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .child(
                        icon(if restore { "triangle-alert" } else { "info" })
                            .size(px(14.))
                            .mt(px(2.))
                            .text_color(if restore { theme::red() } else { theme::purple() }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(if restore {
                                t(
                                    "恢复会启动一个挂载该数据卷的临时容器，把归档内容解压到卷根目录，同名文件会被覆盖；建议先停止使用该数据卷的容器，并在恢复前做好备份。",
                                )
                            } else {
                                t(
                                    "备份会以只读方式挂载数据卷，并启动一个临时辅助容器把卷内容打包到宿主机绝对路径；本地不存在辅助镜像时会自动拉取。",
                                )
                            }),
                    ),
            )
            .into_any_element();
        let footer = modal_footer(
            "vol-backup-cancel",
            "vol-backup-submit",
            if restore {
                t("开始恢复")
            } else {
                t("开始备份")
            },
            Some(if restore { "upload" } else { "download" }),
            restore,
            cx,
        );
        modal_shell(
            if restore {
                t("恢复数据卷")
            } else {
                t("备份数据卷")
            },
            t("通过临时辅助容器把数据卷打包为 tar.gz 归档，或从归档恢复"),
            "database",
            if restore {
                theme::red()
            } else {
                theme::purple()
            },
            600.,
            body,
            footer,
            cx,
        )
    }

    fn render_stack_deploy_modal(&self, m: StackDeployModal, cx: &mut Context<Self>) -> AnyElement {
        let project_value = m.project.read(cx).value().trim().to_string();
        let path_display = m.write_file.clone().unwrap_or_else(|| {
            let name = if project_value.is_empty() {
                "myapp"
            } else {
                &project_value
            };
            cfg::stack_file(name).display().to_string()
        });
        let profile = self
            .config
            .active()
            .cloned()
            .unwrap_or_else(|| Profile::local(EngineKind::Docker));
        let mut parts: Vec<String> = vec![profile.binary.clone()];
        parts.extend(profile.exec_args());
        for part in [
            "compose",
            "-p",
            &shell_quote(if project_value.is_empty() {
                "myapp"
            } else {
                &project_value
            }),
            "-f",
            &shell_quote(&path_display),
            "up",
            "-d",
            "--remove-orphans",
        ] {
            parts.push(part.to_string());
        }
        let preview = parts.join(" ");

        let project_control: Div = if m.locked_project {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .w_full()
                .h(px(38.))
                .px(px(11.))
                .rounded(px(9.))
                .bg(theme::surface2().opacity(0.7))
                .border_1()
                .border_color(theme::border())
                .font_family(theme::FONT_MONO)
                .text_size(px(12.))
                .text_color(theme::text())
                .child(icon("lock").size(px(14.)).text_color(theme::faint()))
                .child(project_value.clone())
        } else {
            input_box(&m.project, true, 38.)
        };

        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(
                        labeled_field(
                            t("应用栈名称"),
                            true,
                            Some(if m.locked_project {
                                t("项目名称已锁定")
                            } else {
                                t("用作 Compose 项目名与容器分组标签")
                            }),
                            project_control,
                        )
                        .flex_1()
                        .min_w(px(0.)),
                    )
                    .child(
                        labeled_field(
                            t("配置文件位置"),
                            false,
                            Some(if m.write_file.is_some() {
                                t("更新时写回原文件")
                            } else {
                                t("由 Whaler 管理")
                            }),
                            div()
                                .flex()
                                .items_center()
                                .w_full()
                                .h(px(38.))
                                .px(px(11.))
                                .rounded(px(9.))
                                .bg(theme::surface2().opacity(0.7))
                                .border_1()
                                .border_color(theme::border())
                                .font_family(theme::FONT_MONO)
                                .text_size(px(11.))
                                .text_color(theme::muted())
                                .child(div().truncate().child(path_display.clone())),
                        )
                        .flex_1()
                        .min_w(px(0.)),
                    ),
            )
            .child(labeled_field(
                t("compose.yaml 内容"),
                true,
                Some(t("Enter 换行 · Esc 取消 · 点击下方按钮部署")),
                textarea_box(&m.yaml, 330.),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::muted())
                    .child(icon("terminal").size(px(14.)).text_color(theme::faint()))
                    .child(t("部署命令预览")),
            )
            .child(code_block(preview, 11.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .p(px(11.))
                    .rounded(px(10.))
                    .bg(theme::blue_soft())
                    .text_color(theme::blue())
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .child(icon("info").size(px(14.)).mt(px(2.)).text_color(theme::blue()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(t(
                                "部署会执行 compose up -d --remove-orphans：已有同名服务在配置变化时会被重建，配置中已删除的孤儿容器会被移除。命名数据卷默认保留。",
                            )),
                    ),
            )
            .into_any_element();
        let footer = modal_footer(
            "stack-cancel",
            "stack-submit",
            if m.locked_project {
                t("保存并部署")
            } else {
                t("部署应用栈")
            },
            Some("rocket"),
            false,
            cx,
        );
        modal_shell(
            if m.locked_project {
                t("更新应用栈配置")
            } else {
                t("部署应用栈")
            },
            t("编辑 Compose YAML 并交给 docker compose / podman compose 部署"),
            "boxes",
            theme::purple(),
            860.,
            body,
            footer,
            cx,
        )
    }

    fn render_templates_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let templates = app_templates();
        let mut grid = div().flex().flex_wrap().gap(px(10.)).w_full();
        for tmpl in templates {
            let tpl = tmpl;
            let name = t(tpl.name);
            let desc = t(tpl.description);
            let category = t(tpl.category);
            grid = grid.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(9.))
                    .w(px(374.))
                    .p(px(14.))
                    .rounded(px(12.))
                    .bg(theme::surface2())
                    .border_1()
                    .border_color(theme::border())
                    .hover(|s| s.border_color(theme::border_hi()))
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
                                    .size(px(36.))
                                    .rounded(px(10.))
                                    .bg(theme::purple_soft())
                                    .text_color(theme::purple())
                                    .child(icon(tpl.icon).size(px(18.))),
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
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .truncate()
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font_family(theme::FONT_MONO)
                                            .text_color(theme::faint())
                                            .truncate()
                                            .child(format!("project: {}", tpl.id)),
                                    ),
                            )
                            .child(pill(category, theme::purple(), theme::purple_soft())),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(px(18.))
                            .text_color(theme::muted())
                            .child(desc),
                    )
                    .child(
                        div().flex().items_center().justify_end().child(
                            btn_secondary_sm(
                                format!("template-use-{}", tpl.id),
                                Some("rocket"),
                                t("使用模板"),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.use_app_template(tpl, cx);
                                },
                            )),
                        ),
                    ),
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .gap(px(11.))
            .w_full()
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::muted())
                    .child(t(
                        "选择模板后会在编辑器中预填 Compose YAML，可调整端口、密码与卷后再部署；模板不包含任何付费或功能限制。",
                    )),
            )
            .child(grid)
            .into_any_element();
        let footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.))
            .px(px(22.))
            .py(px(15.))
            .border_t_1()
            .border_color(theme::border())
            .child(
                btn_ghost("templates-close", None, t("关闭"))
                    .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
            )
            .into_any_element();
        modal_shell(
            t("应用模板"),
            t("常用自托管应用的 Compose 模板，一键预填并部署"),
            "package",
            theme::purple(),
            840.,
            body,
            footer,
            cx,
        )
    }

    fn build_preview(&self, m: &BuildImageModal, cx: &Context<Self>) -> String {
        let profile = self
            .config
            .active()
            .cloned()
            .unwrap_or_else(|| Profile::local(EngineKind::Docker));
        let mut parts: Vec<String> = vec![profile.binary.clone()];
        parts.extend(profile.exec_args());
        parts.push("build".into());
        for tag in split_list(&m.tags.read(cx).value()) {
            parts.push("-t".into());
            parts.push(shell_quote(&tag));
        }
        let dockerfile = m.dockerfile.read(cx).value().trim().to_string();
        if !dockerfile.is_empty() {
            parts.push("-f".into());
            parts.push(shell_quote(&dockerfile));
        }
        for arg in split_list(&m.build_args.read(cx).value()) {
            parts.push("--build-arg".into());
            parts.push(shell_quote(&arg));
        }
        let target = m.target.read(cx).value().trim().to_string();
        if !target.is_empty() {
            parts.push("--target".into());
            parts.push(shell_quote(&target));
        }
        if m.no_cache {
            parts.push("--no-cache".into());
        }
        if m.pull {
            parts.push("--pull".into());
        }
        let context = m.context.read(cx).value().trim().to_string();
        parts.push(shell_quote(if context.is_empty() { "." } else { &context }));
        parts.join(" ")
    }

    fn render_build_image_modal(&self, m: BuildImageModal, cx: &mut Context<Self>) -> AnyElement {
        let preview = self.build_preview(&m, cx);
        let no_cache = m.no_cache;
        let pull = m.pull;
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(
                        labeled_field(
                            t("构建上下文目录"),
                            true,
                            Some(t("包含 Dockerfile 的目录或 Git URL")),
                            input_box(&m.context, true, 38.),
                        )
                        .flex_1()
                        .min_w(px(0.)),
                    )
                    .child(
                        labeled_field(
                            t("Dockerfile 路径"),
                            false,
                            Some(t("留空使用上下文目录下的 Dockerfile")),
                            input_box(&m.dockerfile, true, 38.),
                        )
                        .flex_1()
                        .min_w(px(0.)),
                    ),
            )
            .child(labeled_field(
                t("镜像标签"),
                true,
                Some(t("可填写多个，逗号分隔")),
                input_box(&m.tags, true, 38.),
            ))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .w_full()
                    .child(
                        labeled_field(
                            t("构建参数"),
                            false,
                            Some(t("--build-arg，KEY=VALUE")),
                            input_box(&m.build_args, true, 38.),
                        )
                        .flex_1()
                        .min_w(px(0.)),
                    )
                    .child(
                        labeled_field(
                            t("目标阶段"),
                            false,
                            Some(t("--target（可选）")),
                            input_box(&m.target, false, 38.),
                        )
                        .w(px(210.))
                        .flex_none(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        check_chip(
                            "build-no-cache",
                            no_cache,
                            t("不使用构建缓存"),
                            Some("sparkles"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Modal::BuildImage(m) = &mut this.modal {
                                m.no_cache = !m.no_cache;
                                cx.notify();
                            }
                        })),
                    )
                    .child(
                        check_chip(
                            "build-pull",
                            pull,
                            t("始终拉取最新基础镜像"),
                            Some("download"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Modal::BuildImage(m) = &mut this.modal {
                                m.pull = !m.pull;
                                cx.notify();
                            }
                        })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::muted())
                    .child(icon("terminal").size(px(14.)).text_color(theme::faint()))
                    .child(t("命令预览")),
            )
            .child(code_block(preview, 11.0))
            .into_any_element();
        let footer = modal_footer(
            "build-cancel",
            "build-submit",
            t("开始构建"),
            Some("package"),
            false,
            cx,
        );
        modal_shell(
            t("构建镜像"),
            t("使用 Docker / Podman CLI 从 Dockerfile 构建本地镜像"),
            "package",
            theme::cyan(),
            720.,
            body,
            footer,
            cx,
        )
    }

    fn render_push_image_modal(&self, m: PushImageModal, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(labeled_field(
                t("目标镜像引用"),
                true,
                Some(t("包含仓库地址、名称与标签")),
                input_box(&m.reference, true, 38.),
            ))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .p(px(11.))
                    .rounded(px(10.))
                    .bg(theme::blue_soft())
                    .text_color(theme::blue())
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .child(icon("info").size(px(14.)).mt(px(2.)).text_color(theme::blue()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(t(
                                "推送前请先登录目标仓库并确保标签与仓库路径一致；登录凭据由 docker / podman 自己保存。",
                            )),
                    ),
            )
            .into_any_element();
        let footer = modal_footer(
            "push-cancel",
            "push-submit",
            t("开始推送"),
            Some("upload"),
            false,
            cx,
        );
        modal_shell(
            t("推送镜像"),
            t("把本地镜像推送到远程仓库"),
            "upload",
            theme::accent(),
            560.,
            body,
            footer,
            cx,
        )
    }

    fn render_save_image_modal(&self, m: SaveImageModal, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(labeled_field(
                t("镜像引用"),
                true,
                Some(t("多个镜像用逗号分隔")),
                input_box(&m.references, true, 38.),
            ))
            .child(labeled_field(
                t("保存路径"),
                true,
                Some(t("宿主机上的 .tar 文件")),
                input_box(&m.path, true, 38.),
            ))
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child(t(
                        "使用 docker save / podman save 导出镜像归档，便于离线迁移与备份；相对路径相对于 Whaler 当前工作目录。",
                    )),
            )
            .into_any_element();
        let footer = modal_footer(
            "save-cancel",
            "save-submit",
            t("保存 tar"),
            Some("download"),
            false,
            cx,
        );
        modal_shell(
            t("保存镜像为 tar"),
            t("将本地镜像导出为 tar 归档文件"),
            "download",
            theme::blue(),
            560.,
            body,
            footer,
            cx,
        )
    }

    fn render_load_image_modal(&self, m: LoadImageModal, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(labeled_field(
                t("tar 文件路径"),
                true,
                Some(t("宿主机上的镜像归档")),
                input_box(&m.path, true, 38.),
            ))
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child(t(
                        "使用 docker load / podman load 从 tar 归档导入镜像；支持由 save 导出的归档以及标准 OCI / Docker 归档。",
                    )),
            )
            .into_any_element();
        let footer = modal_footer(
            "load-cancel",
            "load-submit",
            t("加载镜像"),
            Some("upload"),
            false,
            cx,
        );
        modal_shell(
            t("加载镜像 tar"),
            t("从宿主机 tar 归档导入镜像"),
            "upload",
            theme::purple(),
            560.,
            body,
            footer,
            cx,
        )
    }

    fn render_registry_auth_modal(
        &self,
        m: RegistryAuthModal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let logout = m.logout;
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div().flex().items_center().gap(px(8.)).flex_wrap().child(
                    check_chip(
                        "registry-logout-toggle",
                        logout,
                        t("退出登录模式"),
                        Some("power"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Modal::RegistryAuth(m) = &mut this.modal {
                            m.logout = !m.logout;
                            cx.notify();
                        }
                    })),
                ),
            )
            .child(labeled_field(
                t("仓库地址"),
                !logout,
                Some(t("留空表示默认 Docker Hub")),
                input_box(&m.server, true, 38.),
            ));
        if !logout {
            body = body
                .child(labeled_field(
                    t("用户名"),
                    true,
                    None,
                    input_box(&m.username, true, 38.),
                ))
                .child(labeled_field(
                    t("密码或访问令牌"),
                    true,
                    Some(t("通过标准输入传递，仅由引擎保存")),
                    input_box(&m.password, true, 38.),
                ))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .p(px(11.))
                        .rounded(px(10.))
                        .bg(theme::blue_soft())
                        .text_color(theme::blue())
                        .text_size(px(11.5))
                        .line_height(px(18.))
                        .child(icon("info").size(px(14.)).mt(px(2.)).text_color(theme::blue()))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .child(t(
                                    "密码只通过 --password-stdin 传给当前引擎 CLI，不会写入 Whaler 配置或命令预览；凭据由 docker / podman 的登录存储管理。",
                                )),
                        ),
                );
        } else {
            body = body.child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child(t("从当前引擎的登录存储中移除该仓库的凭据。")),
            );
        }
        let footer = modal_footer(
            "registry-cancel",
            "registry-submit",
            if logout {
                t("退出登录")
            } else {
                t("登录仓库")
            },
            Some(if logout { "power" } else { "lock" }),
            false,
            cx,
        );
        modal_shell(
            if logout {
                t("退出镜像仓库")
            } else {
                t("登录镜像仓库")
            },
            t("管理 docker / podman 的仓库登录凭据"),
            "lock",
            theme::accent(),
            560.,
            body.into_any_element(),
            footer,
            cx,
        )
    }

    fn render_commit_container_modal(
        &self,
        m: CommitContainerModal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let reference = m.reference.clone();
        let message = m.message.clone();
        let pause = m.pause;
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(9.))
                    .bg(theme::surface2())
                    .text_size(px(11.5))
                    .text_color(theme::muted())
                    .child(icon("container").size(px(14.)).text_color(theme::faint()))
                    .child(t("目标容器"))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .font_family(theme::FONT_MONO)
                            .text_color(theme::text())
                            .child(m.name.clone()),
                    ),
            )
            .child(labeled_field(
                t("新镜像名称"),
                true,
                Some(t("仓库/名称:标签")),
                input_box(&reference, true, 38.),
            ))
            .child(labeled_field(
                t("提交说明"),
                false,
                Some(t("可选 · 写入镜像元数据")),
                input_box(&message, false, 38.),
            ))
            .child(
                check_chip(
                    "commit-pause",
                    pause,
                    t("提交前暂停容器（保证文件系统一致）"),
                    Some("pause"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Modal::CommitContainer(m) = &mut this.modal {
                        m.pause = !m.pause;
                        cx.notify();
                    }
                })),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child(t(
                        "把容器当前的可写层保存为新镜像，常用于保存调试后的环境或制作快照；不会包含挂载卷中的数据。",
                    )),
            )
            .into_any_element();
        let footer = modal_footer(
            "commit-cancel",
            "commit-submit",
            t("提交为新镜像"),
            Some("package"),
            false,
            cx,
        );
        modal_shell(
            t("提交容器为镜像"),
            t("将容器当前文件系统保存为一个本地镜像"),
            "package",
            theme::cyan(),
            540.,
            body,
            footer,
            cx,
        )
    }

    fn render_export_container_modal(
        &self,
        m: ExportContainerModal,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(9.))
                    .bg(theme::surface2())
                    .text_size(px(11.5))
                    .text_color(theme::muted())
                    .child(icon("container").size(px(14.)).text_color(theme::faint()))
                    .child(t("目标容器"))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .font_family(theme::FONT_MONO)
                            .text_color(theme::text())
                            .child(m.name.clone()),
                    ),
            )
            .child(labeled_field(
                t("导出文件路径"),
                true,
                Some(t("宿主机上的 .tar 文件")),
                input_box(&m.path, true, 38.),
            ))
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child(t(
                        "使用引擎 export 命令把容器文件系统导出为 tar 归档；挂载卷中的数据不包含在内。相对路径会相对于 Whaler 的当前工作目录。",
                    )),
            )
            .into_any_element();
        let footer = modal_footer(
            "export-cancel",
            "export-submit",
            t("导出容器"),
            Some("download"),
            false,
            cx,
        );
        modal_shell(
            t("导出容器文件系统"),
            t("将容器根文件系统保存为宿主机上的 tar 文件"),
            "download",
            theme::blue(),
            540.,
            body,
            footer,
            cx,
        )
    }

    fn render_confirm_modal(&self, m: ConfirmModal, cx: &mut Context<Self>) -> AnyElement {
        let color = if m.danger {
            theme::red()
        } else {
            theme::accent()
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w_full()
            .child(
                div()
                    .text_size(px(13.))
                    .line_height(px(21.))
                    .text_color(theme::text().opacity(0.92))
                    .child(m.message.clone()),
            )
            .when(m.danger, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .text_size(px(11.5))
                        .text_color(theme::amber())
                        .child(icon("triangle-alert").size(px(14.)))
                        .child(t("危险操作 · 执行前请再次确认")),
                )
            })
            .into_any_element();
        let footer = modal_footer(
            "confirm-cancel",
            "confirm-submit",
            m.confirm_label.clone(),
            if m.danger {
                Some("trash-2")
            } else {
                Some("check")
            },
            m.danger,
            cx,
        );
        modal_shell(
            m.title.clone(),
            t("请确认是否继续执行该操作"),
            if m.danger { "triangle-alert" } else { "info" },
            color,
            480.,
            body,
            footer,
            cx,
        )
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Drawer
    // ─────────────────────────────────────────────────────────────────────────

    pub(crate) fn render_drawer(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(drawer) = &self.drawer else {
            return div().into_any_element();
        };
        let (title, subtitle, icon_name, icon_color): (String, String, &'static str, Rgba) =
            match drawer {
                Drawer::Image { image, .. } => (
                    t("镜像详情").into(),
                    image.reference(),
                    "layers",
                    theme::blue(),
                ),
                Drawer::Volume(v) => (
                    t("数据卷详情").into(),
                    v.name.clone(),
                    "database",
                    theme::purple(),
                ),
                Drawer::Network(n) => (
                    t("网络详情").into(),
                    n.name.clone(),
                    "network",
                    theme::amber(),
                ),
                Drawer::Pod(p) => (
                    t("Pod 详情").into(),
                    p.name.clone(),
                    "component",
                    theme::purple(),
                ),
                Drawer::Activity => (
                    t("活动日志").into(),
                    t("当前会话中的变更操作与执行结果").into(),
                    "history",
                    theme::accent(),
                ),
                Drawer::StackLogs { name, .. } => (
                    t("应用栈日志").into(),
                    name.clone(),
                    "scroll-text",
                    theme::purple(),
                ),
            };

        // body + footer per variant
        let mut body = div()
            .id("drawer-body")
            .flex()
            .flex_col()
            .gap(px(14.))
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .px(px(20.))
            .py(px(16.));
        let mut footer: Option<AnyElement> = None;

        match drawer {
            Drawer::Image {
                image,
                detail,
                loading,
                error,
            } => {
                let image = image.clone();
                let ref_name = image.reference();
                let run_ref = if image.is_dangling() {
                    image.id.clone()
                } else {
                    ref_name.clone()
                };
                let push_ref = ref_name.clone();
                let save_ref = run_ref.clone();
                let dangling = image.is_dangling();
                let top_actions = div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(
                        btn_primary("drawer-image-run", Some("rocket"), t("用此镜像运行容器"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.drawer = None;
                                let spec = RunSpec {
                                    image: run_ref.clone(),
                                    ..Default::default()
                                };
                                this.open_run_modal(Some(spec), cx);
                            })),
                    )
                    .child(
                        btn_secondary("drawer-image-copy", Some("copy"), t("复制引用")).on_click(
                            cx.listener({
                                let r = ref_name.clone();
                                move |this, _, _, cx| this.copy_text(r.clone(), t("镜像引用"), cx)
                            }),
                        ),
                    )
                    .when(!dangling, |d| {
                        d.child(
                            btn_secondary("drawer-image-push", Some("upload"), t("推送")).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.open_push_image_modal(push_ref.clone(), cx);
                                }),
                            ),
                        )
                    })
                    .child(
                        btn_secondary("drawer-image-save", Some("download"), t("保存 tar"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_save_image_modal(save_ref.clone(), cx);
                            })),
                    );
                body = body.child(top_actions);
                if *loading {
                    body = body.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .py(px(24.))
                            .text_size(px(12.5))
                            .text_color(theme::muted())
                            .child(
                                icon("loader-circle")
                                    .size(px(16.))
                                    .text_color(theme::accent()),
                            )
                            .child(t("正在读取镜像详细信息…")),
                    );
                } else if let Some(err) = error {
                    body = body.child(error_box(err));
                }
                if let Some(d) = detail {
                    body = body
                        .child(div().flex().gap(px(8.)).children([
                            mini_stat("镜像 ID", short_id(&d.id), theme::text()),
                            mini_stat("体积", format_bytes(d.size_bytes), theme::text()),
                            mini_stat("层数", tf!("{} 层", d.layers), theme::text()),
                        ]))
                        .child(info_card(
                            t("基本信息"),
                            vec![
                                info_row(
                                    t("创建时间"),
                                    crate::backend::models::parse_timestamp(&d.created)
                                        .map(crate::backend::models::humanize_epoch)
                                        .unwrap_or_else(|| d.created.clone()),
                                    false,
                                ),
                                info_row(t("架构"), format!("{} / {}", d.os, d.architecture), true),
                                info_row(
                                    t("作者"),
                                    if d.author.is_empty() {
                                        "—".into()
                                    } else {
                                        d.author.clone()
                                    },
                                    false,
                                ),
                                info_row(
                                    t("工作目录"),
                                    if d.working_dir.is_empty() {
                                        "—".into()
                                    } else {
                                        d.working_dir.clone()
                                    },
                                    true,
                                ),
                                info_row(
                                    "Entrypoint",
                                    if d.entrypoint.is_empty() {
                                        "—".into()
                                    } else {
                                        d.entrypoint.clone()
                                    },
                                    true,
                                ),
                                info_row(
                                    "Cmd",
                                    if d.cmd.is_empty() {
                                        "—".into()
                                    } else {
                                        d.cmd.clone()
                                    },
                                    true,
                                ),
                            ],
                        ))
                        .child(chips_card(t("仓库标签"), &d.repo_tags, theme::blue()))
                        .child(chips_card(t("仓库摘要"), &d.repo_digests, theme::accent()))
                        .child(list_card(t("环境变量"), &d.env, theme::FONT_MONO))
                        .child(info_card(
                            t("标签"),
                            if d.labels.is_empty() {
                                vec![info_row("", t("没有标签"), false)]
                            } else {
                                d.labels.iter().map(|(k, v)| kv_row(k, v, 140.)).collect()
                            },
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(7.))
                                .child(section_label(t("原始 INSPECT JSON")))
                                .child(code_block(d.raw.clone(), 11.0)),
                        );
                }
            }
            Drawer::Volume(v) => {
                let vol = v.clone();
                let name_for_del = vol.name.clone();
                let mp = vol.mountpoint.clone();
                let backup_name = vol.name.clone();
                let restore_name = vol.name.clone();
                let mut users: Vec<Container> = self
                    .snapshot
                    .containers
                    .iter()
                    .filter(|c| {
                        c.mounts.iter().any(|m| {
                            m == &vol.name
                                || m.starts_with(&format!("{}:", vol.name))
                                || m.starts_with(&format!("{} ", vol.name))
                        })
                    })
                    .cloned()
                    .collect();
                users.sort_by(|a, b| a.name.cmp(&b.name));
                let mut usage_rows = div().flex().flex_col().gap(px(4.));
                if users.is_empty() {
                    usage_rows = usage_rows.child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::faint())
                            .child(t("当前没有容器挂载此数据卷")),
                    );
                }
                for (ui, c) in users.iter().enumerate() {
                    let cid = c.id.clone();
                    usage_rows = usage_rows.child(
                        div()
                            .id(format!("vol-user-{ui}"))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(9.))
                            .py(px(6.))
                            .rounded(px(9.))
                            .bg(theme::surface2().opacity(0.6))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::surface3()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.drawer = None;
                                this.open_container(cid.clone(), ContainerTab::Overview, cx);
                            }))
                            .child(dot(theme::state_color(&c.state), 6.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .truncate()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(c.name.clone()),
                            )
                            .child(state_pill(&c.state, c.state_label()))
                            .child(
                                icon("chevron-right")
                                    .size(px(14.))
                                    .text_color(theme::faint()),
                            ),
                    );
                }
                body = body
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .flex_wrap()
                            .child(
                                btn_secondary("drawer-vol-copy", Some("copy"), t("复制挂载点"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.copy_text(mp.clone(), t("挂载点"), cx)
                                    })),
                            )
                            .child(
                                btn_secondary("drawer-vol-backup", Some("download"), t("备份"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.open_volume_backup_modal(
                                            backup_name.clone(),
                                            false,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                btn_secondary("drawer-vol-restore", Some("upload"), t("恢复备份"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.open_volume_backup_modal(
                                            restore_name.clone(),
                                            true,
                                            cx,
                                        );
                                    })),
                            ),
                    )
                    .child(
                        card_pad()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(section_label(t("挂载此数据卷的容器")))
                            .child(usage_rows),
                    )
                    .child(info_card(
                        t("概要"),
                        vec![
                            info_row(t("名称"), vol.name.clone(), true),
                            info_row(
                                t("驱动"),
                                if vol.driver.is_empty() {
                                    "—".into()
                                } else {
                                    vol.driver.clone()
                                },
                                false,
                            ),
                            info_row(
                                t("作用域"),
                                if vol.scope.is_empty() {
                                    "local".into()
                                } else {
                                    vol.scope.clone()
                                },
                                false,
                            ),
                            info_row(
                                t("创建时间"),
                                if vol.created.is_empty() {
                                    "—".into()
                                } else {
                                    vol.created.clone()
                                },
                                false,
                            ),
                            info_row(t("挂载点"), vol.mountpoint.clone(), true),
                        ],
                    ))
                    .child(pairs_card(t("标签"), &vol.labels))
                    .child(pairs_card(t("驱动选项"), &vol.options))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(7.))
                            .child(section_label(t("原始 INSPECT JSON")))
                            .child(code_block(
                                if vol.raw.is_empty() {
                                    "{}".into()
                                } else {
                                    vol.raw.clone()
                                },
                                11.,
                            )),
                    );
                footer = Some(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(20.))
                        .py(px(14.))
                        .border_t_1()
                        .border_color(theme::border())
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(theme::faint())
                                .child(t("正在被容器使用的数据卷无法删除")),
                        )
                        .child(
                            btn_danger_ghost("drawer-vol-delete", Some("trash-2"), t("删除数据卷")).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.drawer = None;
                                    this.open_confirm(
                                        ConfirmModal {
                                            title: t("删除数据卷").into(),
                                            message: tf!("确定要删除数据卷「{}」吗？卷内的持久化数据将被永久删除，无法恢复。", name_for_del),
                                            confirm_label: t("删除数据卷").into(),
                                            danger: true,
                                            action: ConfirmAction::RemoveVolume { name: name_for_del.clone() },
                                        },
                                        cx,
                                    );
                                },
                            )),
                        )
                        .into_any_element(),
                );
            }
            Drawer::Network(n) => {
                let net = n.clone();
                let default_net =
                    matches!(net.name.as_str(), "bridge" | "host" | "none" | "podman");
                body = body
                    .child(info_card(
                        t("概要"),
                        vec![
                            info_row(t("名称"), net.name.clone(), true),
                            info_row("ID", short_id(&net.id), true),
                            info_row(t("驱动"), net.driver.clone(), false),
                            info_row(t("作用域"), net.scope.clone(), false),
                            info_row(
                                t("子网"),
                                if net.subnet.is_empty() {
                                    "—".into()
                                } else {
                                    net.subnet.clone()
                                },
                                true,
                            ),
                            info_row(
                                t("网关"),
                                if net.gateway.is_empty() {
                                    "—".into()
                                } else {
                                    net.gateway.clone()
                                },
                                true,
                            ),
                            info_row(
                                t("内部网络"),
                                if net.internal { t("是") } else { t("否") }.to_string(),
                                false,
                            ),
                            info_row(
                                "IPv6",
                                if net.ipv6 {
                                    t("已启用")
                                } else {
                                    t("未启用")
                                }
                                .to_string(),
                                false,
                            ),
                            info_row(
                                t("创建时间"),
                                if net.created.is_empty() {
                                    "—".into()
                                } else {
                                    net.created.clone()
                                },
                                false,
                            ),
                        ],
                    ))
                    .child(chips_card(
                        t("已连接容器"),
                        &net.containers,
                        theme::accent(),
                    ))
                    .child({
                        let mut rows = div().flex().flex_col().gap(px(4.));
                        let containers = self.snapshot.containers.clone();
                        if containers.is_empty() {
                            rows = rows.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme::faint())
                                    .child(t("当前没有容器可连接到该网络")),
                            );
                        }
                        let default_net =
                            matches!(net.name.as_str(), "bridge" | "host" | "none" | "podman");
                        for (ci, c) in containers.iter().enumerate() {
                            let connected = net.containers.iter().any(|n| n == &c.name)
                                || c.networks.iter().any(|n| n == &net.name);
                            let net_name = net.name.clone();
                            let container_name = c.name.clone();
                            let action: AnyElement = if connected {
                                btn_danger_ghost_sm(
                                    format!("net-disconnect-{ci}"),
                                    Some("x"),
                                    t("断开"),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.disconnect_container_from_network(
                                        net_name.clone(),
                                        container_name.clone(),
                                        cx,
                                    );
                                }))
                                .into_any_element()
                            } else {
                                btn_soft_sm(format!("net-connect-{ci}"), Some("plus"), t("连接"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.connect_container_to_network(
                                            net_name.clone(),
                                            container_name.clone(),
                                            cx,
                                        );
                                    }))
                                    .into_any_element()
                            };
                            rows = rows.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .px(px(9.))
                                    .py(px(6.))
                                    .rounded(px(9.))
                                    .bg(theme::surface2().opacity(0.6))
                                    .child(dot(theme::state_color(&c.state), 6.))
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
                                                    .truncate()
                                                    .child(c.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.))
                                                    .font_family(theme::FONT_MONO)
                                                    .text_color(theme::faint())
                                                    .truncate()
                                                    .child(c.image.clone()),
                                            ),
                                    )
                                    .child(action),
                            );
                        }
                        card_pad()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.))
                                    .child(section_label(t("连接容器")))
                                    .when(default_net, |d| {
                                        d.child(pill(
                                            t("内置网络"),
                                            theme::faint(),
                                            theme::surface2(),
                                        ))
                                    }),
                            )
                            .child(rows)
                    })
                    .child(pairs_card(t("标签"), &net.labels))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(7.))
                            .child(section_label(t("原始 INSPECT JSON")))
                            .child(code_block(
                                if net.raw.is_empty() {
                                    "{}".into()
                                } else {
                                    net.raw.clone()
                                },
                                11.,
                            )),
                    );
                let name = net.name.clone();
                footer = Some(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(20.))
                        .py(px(14.))
                        .border_t_1()
                        .border_color(theme::border())
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(theme::faint())
                                .child(if default_net { t("引擎内置网络不可删除") } else { t("仍有容器连接时无法删除网络") }),
                        )
                        .when(!default_net, |d| {
                            d.child(
                                btn_danger_ghost("drawer-net-delete", Some("trash-2"), t("删除网络")).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.drawer = None;
                                        this.open_confirm(
                                            ConfirmModal {
                                                title: t("删除网络").into(),
                                                message: tf!("确定要删除网络「{}」吗？请确保没有容器仍在使用它。", name),
                                                confirm_label: t("删除网络").into(),
                                                danger: true,
                                                action: ConfirmAction::RemoveNetwork { name: name.clone() },
                                            },
                                            cx,
                                        );
                                    },
                                )),
                            )
                        })
                        .into_any_element(),
                );
            }
            Drawer::Pod(p) => {
                let pod = p.clone();
                let pod_name = pod.name.clone();
                let mut cl = div().flex().flex_col().gap(px(4.));
                if pod.containers.is_empty() {
                    cl = cl.child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::faint())
                            .child(t("此 Pod 中没有业务容器")),
                    );
                }
                for c in &pod.containers {
                    cl = cl.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .py(px(5.))
                            .child(dot(theme::state_color(&c.status.to_lowercase()), 6.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .truncate()
                                    .text_size(px(12.))
                                    .text_color(theme::text())
                                    .child(c.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_family(theme::FONT_MONO)
                                    .text_color(theme::faint())
                                    .child(short_id(&c.id)),
                            )
                            .child(pill(c.status.clone(), theme::muted(), theme::surface2())),
                    );
                }
                body = body
                    .child(info_card(
                        t("概要"),
                        vec![
                            info_row(t("名称"), pod.name.clone(), true),
                            info_row("ID", short_id(&pod.id), true),
                            info_row(t("状态"), pod.state_label().to_string(), false),
                            info_row(t("创建时间"), pod.created.clone(), false),
                            info_row(t("基础设施容器"), short_id(&pod.infra_id), true),
                            info_row(
                                t("网络"),
                                if pod.networks.is_empty() {
                                    "—".into()
                                } else {
                                    pod.networks.join(", ")
                                },
                                true,
                            ),
                        ],
                    ))
                    .child(
                        card_pad()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(section_label(t("包含的容器")))
                            .child(cl),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(7.))
                            .child(section_label(t("原始 JSON")))
                            .child(code_block(
                                if pod.raw.is_empty() {
                                    "{}".into()
                                } else {
                                    pod.raw.clone()
                                },
                                11.,
                            )),
                    );
                footer = Some(
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .px(px(20.))
                        .py(px(14.))
                        .border_t_1()
                        .border_color(theme::border())
                        .child(
                            btn_danger_ghost("drawer-pod-delete", Some("trash-2"), t("删除 Pod")).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.drawer = None;
                                    this.open_confirm(
                                        ConfirmModal {
                                            title: t("删除 Pod").into(),
                                            message: tf!("确定要强制删除 Pod「{}」及其中的所有容器吗？未持久化的数据将丢失。", pod_name),
                                            confirm_label: t("删除 Pod").into(),
                                            danger: true,
                                            action: ConfirmAction::RemovePod { name: pod_name.clone() },
                                        },
                                        cx,
                                    );
                                },
                            )),
                        )
                        .into_any_element(),
                );
            }
            Drawer::StackLogs {
                name,
                logs,
                loading,
                error,
                ..
            } => {
                let logs = logs.clone();
                let loading = *loading;
                let error = error.clone();
                let name_copy = name.clone();
                let logs_copy = logs.clone();
                let mut actions = div().flex().items_center().gap(px(8.)).flex_wrap();
                actions = actions.child(
                    btn_secondary(
                        "drawer-stack-logs-refresh",
                        Some("rotate-cw"),
                        t("刷新日志"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.reload_stack_logs(cx))),
                );
                if !logs_copy.trim().is_empty() {
                    actions = actions.child(
                        btn_secondary("drawer-stack-logs-copy", Some("copy"), t("复制日志"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_text(logs_copy.clone(), t("应用栈日志"), cx);
                            })),
                    );
                }
                body = body.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .p(px(11.))
                        .rounded(px(11.))
                        .bg(theme::purple_soft())
                        .child(icon("boxes").size(px(16.)).text_color(theme::purple()))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text())
                                        .truncate()
                                        .child(name_copy),
                                )
                                .child(div().text_size(px(10.5)).text_color(theme::muted()).child(
                                    t("Compose 日志 · 最近 300 行（回退模式为每容器 120 行）"),
                                )),
                        ),
                );
                body = body.child(actions);
                if let Some(err) = error {
                    body = body.child(error_box(&err));
                }
                if loading && logs.trim().is_empty() {
                    body = body.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .py(px(24.))
                            .text_size(px(12.5))
                            .text_color(theme::muted())
                            .child(
                                icon("loader-circle")
                                    .size(px(16.))
                                    .text_color(theme::accent()),
                            )
                            .child(t("正在读取应用栈日志…")),
                    );
                } else if logs.trim().is_empty() {
                    body = body.child(empty_state(
                        "scroll-text",
                        theme::faint(),
                        t("暂无日志输出"),
                        t("容器启动并产生输出后，这里会显示最近的日志"),
                    ));
                } else {
                    body = body.child(code_block(logs, 11.0));
                }
            }
            Drawer::Activity => {
                if self.activity.is_empty() {
                    body = body.child(empty_state(
                        "history",
                        theme::faint(),
                        t("还没有操作记录"),
                        t("启动、停止、删除、拉取等变更操作及结果会记录在这里"),
                    ));
                } else {
                    let mut list = div().flex().flex_col().gap(px(8.));
                    for a in self.activity.iter().rev().take(80) {
                        let color = if a.ok { theme::green() } else { theme::red() };
                        let time = chrono::Local
                            .timestamp_opt(a.time, 0)
                            .single()
                            .map(|d| d.format("%H:%M:%S").to_string())
                            .unwrap_or_default();
                        list = list.child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(10.))
                                .p(px(11.))
                                .rounded(px(11.))
                                .bg(theme::surface2().opacity(0.75))
                                .border_1()
                                .border_color(theme::border())
                                .child(dot(color, 7.).mt(px(5.)))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .gap(px(3.))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(8.))
                                                .child(
                                                    div()
                                                        .text_size(px(12.5))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(theme::text())
                                                        .child(a.title.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .font_family(theme::FONT_MONO)
                                                        .text_color(theme::faint())
                                                        .child(time),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .line_height(px(17.))
                                                .text_color(if a.ok {
                                                    theme::muted()
                                                } else {
                                                    theme::red().opacity(0.9)
                                                })
                                                .child(a.detail.clone()),
                                        ),
                                ),
                        );
                    }
                    body = body.child(list);
                }
                footer = Some(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(20.))
                        .py(px(14.))
                        .border_t_1()
                        .border_color(theme::border())
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(theme::faint())
                                .child(tf!(
                                    "共 {} 条记录 · 自动保存在本地，最多保留 150 条",
                                    self.activity.len()
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .child(
                                    btn_ghost_sm(
                                        "drawer-activity-copy",
                                        Some("copy"),
                                        t("复制 JSON"),
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            let json = serde_json::to_string_pretty(&this.activity)
                                                .unwrap_or_else(|_| "[]".into());
                                            this.copy_text(json, t("活动日志"), cx);
                                        },
                                    )),
                                )
                                .child(
                                    btn_ghost_sm(
                                        "drawer-activity-clear",
                                        Some("trash-2"),
                                        t("清空记录"),
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.clear_activity(cx);
                                        },
                                    )),
                                ),
                        )
                        .into_any_element(),
                );
            }
        }

        let mut panel = div()
            .id("drawer-panel")
            .flex()
            .flex_col()
            .w(px(560.))
            .h_full()
            .bg(theme::surface())
            .border_l_1()
            .border_color(theme::border_hi())
            .shadow_lg()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .px(px(20.))
                    .py(px(16.))
                    .border_b_1()
                    .border_color(theme::border())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .size(px(36.))
                            .rounded(px(10.))
                            .bg(icon_color.opacity(0.14))
                            .text_color(icon_color)
                            .child(icon(icon_name).size(px(18.))),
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
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(theme::muted())
                                    .truncate()
                                    .child(subtitle),
                            ),
                    )
                    .child(
                        icon_btn("drawer-close", "x", theme::muted(), theme::text())
                            .on_click(cx.listener(|this, _, _, cx| this.close_drawer(cx))),
                    ),
            )
            .child(body);
        if let Some(f) = footer {
            panel = panel.child(f);
        }

        div()
            .id("drawer-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .justify_end()
            .bg(theme::overlay())
            .on_click(cx.listener(|this, _, _, cx| this.close_drawer(cx)))
            .child(panel)
            .into_any_element()
    }
}

fn error_box(err: &str) -> Div {
    div()
        .w_full()
        .p(px(12.))
        .rounded(px(10.))
        .bg(theme::red_soft())
        .border_1()
        .border_color(theme::red().opacity(0.3))
        .text_size(px(11.5))
        .line_height(px(18.))
        .text_color(theme::red())
        .child(err.to_string())
}

fn mini_stat(label: &'static str, value: String, color: Rgba) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(3.))
        .flex_1()
        .min_w(px(0.))
        .p(px(10.))
        .rounded(px(10.))
        .bg(theme::surface2())
        .border_1()
        .border_color(theme::border())
        .child(
            div()
                .text_size(px(10.))
                .text_color(theme::faint())
                .child(label),
        )
        .child(
            div()
                .text_size(px(12.5))
                .font_family(theme::FONT_MONO)
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .truncate()
                .child(value),
        )
        .into_any_element()
}

fn info_card(title: &'static str, rows: Vec<Div>) -> Div {
    card_pad()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(section_label(title))
        .child(div().w_full().h(px(5.)))
        .children(rows)
}

fn list_card(title: &'static str, items: &[String], font: &'static str) -> Div {
    let mut col = div().flex().flex_col().gap(px(4.));
    if items.is_empty() {
        col = col.child(
            div()
                .text_size(px(12.))
                .text_color(theme::faint())
                .child(t("暂无数据")),
        );
    } else {
        for it in items {
            col = col.child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(17.))
                    .font_family(font)
                    .text_color(theme::text().opacity(0.88))
                    .child(it.clone()),
            );
        }
    }
    card_pad()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(section_label(title))
        .child(col)
}

fn chips_card(title: &'static str, items: &[String], color: Rgba) -> Div {
    let mut wrap = div().flex().items_center().gap(px(5.)).flex_wrap();
    if items.is_empty() {
        wrap = wrap.child(
            div()
                .text_size(px(12.))
                .text_color(theme::faint())
                .child(t("暂无")),
        );
    } else {
        for it in items {
            wrap = wrap.child(
                div()
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(6.))
                    .bg(color.opacity(0.11))
                    .text_color(color)
                    .font_family(theme::FONT_MONO)
                    .text_size(px(10.5))
                    .child(it.clone()),
            );
        }
    }
    card_pad()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(section_label(title))
        .child(wrap)
}

fn pairs_card(title: &'static str, map: &std::collections::BTreeMap<String, String>) -> Div {
    let rows: Vec<Div> = if map.is_empty() {
        vec![
            div()
                .py(px(4.))
                .text_size(px(11.5))
                .text_color(theme::faint())
                .child(t("暂无")),
        ]
    } else {
        map.iter().map(|(k, v)| kv_row(k, v, 132.)).collect()
    };
    info_card(title, rows)
}

fn theme_help_box(items: &[(&'static str, &'static str)]) -> Div {
    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(7.))
        .p(px(12.))
        .rounded(px(10.))
        .bg(theme::code_bg())
        .border_1()
        .border_color(theme::border());
    for (k, v) in items {
        col = col.child(
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .text_size(px(11.5))
                .line_height(px(17.))
                .child(
                    div()
                        .flex_none()
                        .w(px(86.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text().opacity(0.9))
                        .child(*k),
                )
                .child(
                    div()
                        .flex_1()
                        .font_family(theme::FONT_MONO)
                        .text_color(theme::muted())
                        .child(*v),
                ),
        );
    }
    col
}
