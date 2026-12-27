use crate::app::*;
use crate::assets::icon;
use crate::backend::config as cfg;
use crate::backend::models::EngineKind;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, div, px, rgb};

fn section_header(title: &'static str, desc: &'static str) -> AnyElement {
    div()
        .flex()
        .flex_col()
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
                .child(desc),
        )
        .into_any_element()
}

impl Whaler {
    pub(crate) fn render_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let active_id = self.config.active_profile.clone();

        // ── Engines ──
        let mut profiles_grid = div().grid().grid_cols(2).gap(px(10.)).w_full();
        for (i, p) in self.config.profiles.iter().enumerate() {
            let active = p.id == active_id;
            let kind = p.kind;
            let colors = if active { kind.accent() } else { 0x2C3F53 };
            let pid = p.id.clone();
            let pid_del = p.id.clone();
            let args_text = if p.args.is_empty() {
                format!("{}  (无额外参数)", p.binary)
            } else {
                format!("{} {}", p.binary, p.args.join(" "))
            };
            let mut card = card_pad()
                .flex()
                .flex_col()
                .gap(px(10.))
                .min_w(px(0.))
                .bg(if active {
                    rgb(0x11212B)
                } else {
                    theme::surface()
                })
                .border_color(rgb(colors).opacity(if active { 0.5 } else { 1.0 }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(kind_tile(kind, 38.))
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
                                        .gap(px(6.))
                                        .min_w(px(0.))
                                        .child(
                                            div()
                                                .min_w(px(0.))
                                                .truncate()
                                                .text_size(px(14.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::text())
                                                .child(p.name.clone()),
                                        )
                                        .child(pill(
                                            kind.display(),
                                            rgb(kind.accent()),
                                            rgb(kind.accent()).opacity(0.14),
                                        ))
                                        .when(active, |d| {
                                            d.child(pill_icon(
                                                "check",
                                                "当前使用",
                                                theme::accent(),
                                                theme::accent_soft(),
                                            ))
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .font_family(theme::FONT_MONO)
                                        .text_color(theme::faint())
                                        .truncate()
                                        .child(format!(
                                            "id: {} · {}",
                                            p.id,
                                            if p.enabled { "已启用" } else { "已停用" }
                                        )),
                                ),
                        ),
                )
                .child(code_block(args_text, 11.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(div().text_size(px(10.5)).text_color(theme::faint()).child(
                            match kind {
                                EngineKind::Docker => {
                                    "通过 docker CLI 调用，兼容 Docker Context 与远程守护进程"
                                }
                                EngineKind::Podman => {
                                    "通过 podman CLI 调用，原生支持 Pod 与 rootless 容器"
                                }
                            },
                        ))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .when(!active, |d| {
                                    d.child(
                                        btn_secondary_sm(
                                            format!("profile-use-{i}"),
                                            Some("zap"),
                                            "设为当前",
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.switch_profile(pid.clone(), cx);
                                            }),
                                        ),
                                    )
                                })
                                .child(
                                    btn_danger_ghost_sm(
                                        format!("profile-delete-{i}"),
                                        Some("trash-2"),
                                        "删除",
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.remove_profile(pid_del.clone(), cx);
                                        },
                                    )),
                                ),
                        ),
                );
            if active {
                card = card.border_1();
            }
            profiles_grid = profiles_grid.child(card);
        }
        profiles_grid = profiles_grid.child(
            div()
                .id("settings-add-profile-card")
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(7.))
                .min_h(px(150.))
                .rounded(px(14.))
                .border_1()
                .border_dashed()
                .border_color(theme::border_hi())
                .cursor_pointer()
                .text_color(theme::muted())
                .hover(|s| {
                    s.bg(theme::surface())
                        .border_color(theme::accent().opacity(0.55))
                        .text_color(theme::accent())
                })
                .on_click(cx.listener(|this, _, _, cx| this.open_add_profile_modal(cx)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(38.))
                        .rounded(px(11.))
                        .bg(theme::surface2())
                        .child(icon("plus").size(px(19.))),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("添加 Docker / Podman 连接"),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::faint())
                        .child("本地、远程 Context 或自定义二进制路径"),
                ),
        );
        let engines_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(section_header(
                "引擎连接",
                "Whaler 通过官方 CLI 同时兼容 Docker 与 Podman；可配置多个连接并在侧边栏一键切换",
            ))
            .child(profiles_grid);

        // ── Preferences ──
        let mut refresh_chips = div().flex().items_center().gap(px(6.)).flex_wrap();
        for (secs, label) in [
            (2u64, "2 秒"),
            (5, "5 秒"),
            (10, "10 秒"),
            (30, "30 秒"),
            (0, "手动刷新"),
        ] {
            let active = self.config.refresh_secs == secs;
            let mut chip = div()
                .id(format!("refresh-chip-{secs}"))
                .flex()
                .items_center()
                .justify_center()
                .h(px(32.))
                .px(px(12.))
                .rounded(px(8.))
                .cursor_pointer()
                .border_1()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM);
            if active {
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
            refresh_chips = refresh_chips.child(
                chip.child(label)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_refresh_secs(secs, cx))),
            );
        }
        let pref_row1 = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .flex_wrap()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(280.))
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child("自动刷新间隔"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::muted())
                            .child("定期重新读取容器、镜像、资源统计与磁盘占用；执行变更任务时会自动让路，避免状态竞争"),
                    ),
            )
            .child(refresh_chips);
        let pref_row2 = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .flex_wrap()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(280.))
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child("界面主题"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::muted())
                            .child("深海夜色（Deep Ocean）— 为长时间运维设计的低眩光深色配色，使用 GPU 加速渲染"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .p(px(5.))
                            .rounded(px(9.))
                            .bg(theme::surface2())
                            .border_1()
                            .border_color(theme::border())
                            .children([
                                div().size(px(16.)).rounded_full().bg(theme::accent()),
                                div().size(px(16.)).rounded_full().bg(theme::blue()),
                                div().size(px(16.)).rounded_full().bg(theme::purple()),
                                div().size(px(16.)).rounded_full().bg(theme::amber()),
                                div().size(px(16.)).rounded_full().bg(rgb(0x0A0F16)).border_1().border_color(theme::border_hi()),
                            ]),
                    )
                    .child(pill_icon("check", "已启用", theme::accent(), theme::accent_soft())),
            );
        let shortcut_l = |keys: &[&'static str], label: &'static str| -> AnyElement {
            let mut row = div().flex().items_center().gap(px(5.));
            for k in keys {
                row = row.child(kbd(*k));
            }
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(row)
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::muted())
                        .child(label),
                )
                .into_any_element()
        };
        let pref_row3 = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .flex_wrap()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(280.))
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child("键盘快捷键"),
                    )
                    .child(div().text_size(px(11.5)).text_color(theme::muted()).child(
                        "输入框内使用 Enter 提交、Esc 取消；命令面板支持方向键选择与回车执行",
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .flex_wrap()
                    .child(shortcut_l(
                        &[
                            if cfg!(target_os = "macos") {
                                "⌘"
                            } else {
                                "Ctrl"
                            },
                            "K",
                        ],
                        "命令面板",
                    ))
                    .child(shortcut_l(
                        &[
                            if cfg!(target_os = "macos") {
                                "⌘"
                            } else {
                                "Ctrl"
                            },
                            "R",
                        ],
                        "刷新",
                    ))
                    .child(shortcut_l(&["Esc"], "关闭浮层")),
            );
        let prefs_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(14.))
            .w_full()
            .child(section_header("刷新与界面", "调整自动同步频率与查看快捷键"))
            .child(pref_row1)
            .child(divider())
            .child(pref_row2)
            .child(divider())
            .child(pref_row3);

        // ── Presets ──
        let mut preset_rows = div().flex().flex_col().w_full();
        if self.config.presets.is_empty() {
            preset_rows = preset_rows.child(
                div()
                    .py(px(14.))
                    .text_size(px(12.))
                    .text_color(theme::faint())
                    .child("还没有启动模板。运行容器时勾选「保存为启动模板」即可在这里管理。"),
            );
        } else {
            for (i, p) in self.config.presets.iter().enumerate() {
                let spec = p.spec.clone();
                let pid = p.id.clone();
                preset_rows = preset_rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .py(px(8.))
                        .px(px(6.))
                        .rounded(px(10.))
                        .border_b_1()
                        .border_color(theme::border().opacity(0.55))
                        .hover(|s| s.bg(theme::surface2()))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .size(px(32.))
                                .rounded(px(9.))
                                .bg(theme::accent_soft())
                                .text_color(theme::accent())
                                .child(icon("rocket").size(px(16.))),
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
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::text())
                                                .child(p.name.clone()),
                                        )
                                        .child(pill(
                                            if p.builtin { "内置" } else { "自定义" },
                                            if p.builtin {
                                                theme::faint()
                                            } else {
                                                theme::accent()
                                            },
                                            if p.builtin {
                                                theme::surface2()
                                            } else {
                                                theme::accent_soft()
                                            },
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(theme::faint())
                                        .truncate()
                                        .child(if p.description.is_empty() {
                                            p.spec.image.clone()
                                        } else {
                                            p.description.clone()
                                        }),
                                ),
                        )
                        .child(
                            btn_ghost_sm(format!("preset-use-{i}"), Some("play"), "使用").on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.open_run_modal(Some(spec.clone()), cx);
                                }),
                            ),
                        )
                        .child(
                            icon_btn(
                                format!("preset-delete-{i}"),
                                "trash-2",
                                theme::faint(),
                                theme::red(),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.remove_preset(&pid, cx);
                                },
                            )),
                        ),
                );
            }
        }
        let presets_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .child(section_header(
                        "快速启动模板",
                        "把常用镜像、端口、环境变量与数据卷保存为模板，一键填入运行面板；模板随配置持久化保存",
                    ))
                    .child(
                        btn_secondary_sm("settings-new-template", Some("plus"), "新建模板").on_click(
                            cx.listener(|this, _, _, cx| this.open_run_modal(None, cx)),
                        ),
                    ),
            )
            .child(preset_rows);

        // ── About ──
        let config_path = cfg::config_path().to_string_lossy().to_string();
        let path_copy = config_path.clone();
        let about_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(13.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(brand_mark(42.))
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
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .child(format!("Whaler v{APP_VERSION}")),
                                    )
                                    .child(pill("GPUI 0.3", theme::accent(), theme::accent_soft())),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(theme::muted())
                                    .child("Docker / Podman 双引擎桌面容器工作台 · 使用 Rust 与 GPUI 构建，支持 Linux、macOS 与 Windows"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .flex_none()
                            .flex_wrap()
                            .child(pill("Rust", theme::muted(), theme::surface2()))
                            .child(pill("Docker CLI", theme::blue(), theme::blue_soft()))
                            .child(pill("Podman CLI", theme::purple(), theme::purple_soft())),
                    ),
            )
            .child(divider())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .flex_wrap()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .flex_1()
                            .min_w(px(280.))
                            .child(icon("folder").size(px(15.)).text_color(theme::faint()))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(11.))
                                    .text_color(theme::muted())
                                    .child(config_path.clone()),
                            ),
                    )
                    .child(
                        btn_secondary_sm("settings-copy-config", Some("copy"), "复制路径").on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.copy_text(path_copy.clone(), "配置文件路径", cx);
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child("引擎连接、自动刷新间隔与启动模板保存在此 JSON 文件中；Whaler 不会上传任何容器数据或凭据。容器操作均通过本机 Docker / Podman CLI 执行，并受当前用户权限约束。"),
            );

        div()
            .id("settings-page")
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
                    .child(engines_card)
                    .child(prefs_card)
                    .child(presets_card)
                    .child(about_card),
            )
            .into_any_element()
    }
}
