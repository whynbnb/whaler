use crate::app::*;
use crate::assets::icon;
use crate::backend::config as cfg;
use crate::backend::models::EngineKind;
use crate::i18n::t;
use crate::i18n::{self, LanguageMode};
use crate::tf;
use crate::theme::{self, ThemeMode};
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, ElementId, FontWeight, Stateful, div, px, relative};

fn section_header(
    title: impl Into<gpui::SharedString>,
    desc: impl Into<gpui::SharedString>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(14.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text())
                .child(title.into()),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(theme::muted())
                .child(desc.into()),
        )
        .into_any_element()
}

fn option_chip(
    id: impl Into<ElementId>,
    label: &'static str,
    icon_name: Option<&'static str>,
    active: bool,
) -> Stateful<Div> {
    let mut chip = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .h(px(34.))
        .px(px(12.))
        .rounded(px(9.))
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
    if let Some(name) = icon_name {
        let color = if active {
            theme::accent()
        } else {
            theme::muted()
        };
        chip = chip.child(icon(name).size(px(14.)).text_color(color));
    }
    chip.child(label)
}

impl Whaler {
    pub(crate) fn render_settings_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let active_id = self.config.active_profile.clone();

        // ── Appearance & language ──
        let theme_mode = self.config.theme;
        let language_mode = self.config.language;
        let variant_name = match theme::variant() {
            theme::ThemeVariant::Dark => t("深色 · 深海夜色"),
            theme::ThemeVariant::Light => t("浅色 · 晨雾"),
        };
        let theme_desc = tf!(
            "当前生效：{} · 选择「跟随系统」会匹配操作系统外观并实时切换",
            variant_name
        );
        let theme_dots = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .p(px(5.))
            .rounded(px(9.))
            .bg(theme::surface2())
            .border_1()
            .border_color(theme::border())
            .children([
                div().size(px(15.)).rounded_full().bg(theme::accent()),
                div().size(px(15.)).rounded_full().bg(theme::blue()),
                div().size(px(15.)).rounded_full().bg(theme::purple()),
                div().size(px(15.)).rounded_full().bg(theme::amber()),
                div()
                    .size(px(15.))
                    .rounded_full()
                    .bg(theme::bg())
                    .border_1()
                    .border_color(theme::border_hi()),
            ]);
        let theme_chips = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_wrap()
            .child(
                option_chip(
                    "theme-chip-system",
                    t("跟随系统"),
                    Some("monitor"),
                    theme_mode == ThemeMode::System,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.set_theme_mode(ThemeMode::System, window, cx)
                })),
            )
            .child(
                option_chip(
                    "theme-chip-dark",
                    t("深色"),
                    Some("moon"),
                    theme_mode == ThemeMode::Dark,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.set_theme_mode(ThemeMode::Dark, window, cx)
                })),
            )
            .child(
                option_chip(
                    "theme-chip-light",
                    t("浅色"),
                    Some("sun"),
                    theme_mode == ThemeMode::Light,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.set_theme_mode(ThemeMode::Light, window, cx)
                })),
            );
        let theme_row = div()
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
                    .min_w(px(300.))
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("界面主题")),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::muted())
                            .child(theme_desc),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(theme_dots)
                    .child(theme_chips),
            );

        let current_lang = match i18n::language() {
            i18n::Lang::Zh => t("简体中文"),
            i18n::Lang::En => "English",
        };
        let system_lang = match i18n::system_language() {
            i18n::Lang::Zh => t("简体中文"),
            i18n::Lang::En => "English",
        };
        let lang_desc = tf!(
            "当前生效：{} · 系统语言：{} · 切换后界面文字立即更新",
            current_lang,
            system_lang
        );
        let language_chips = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .flex_wrap()
            .child(
                option_chip(
                    "language-chip-system",
                    t("跟随系统"),
                    Some("monitor"),
                    language_mode == LanguageMode::System,
                )
                .on_click(
                    cx.listener(|this, _, _, cx| this.set_language_mode(LanguageMode::System, cx)),
                ),
            )
            .child(
                option_chip(
                    "language-chip-zh",
                    t("简体中文"),
                    Some("languages"),
                    language_mode == LanguageMode::Zh,
                )
                .on_click(
                    cx.listener(|this, _, _, cx| this.set_language_mode(LanguageMode::Zh, cx)),
                ),
            )
            .child(
                option_chip(
                    "language-chip-en",
                    "English",
                    Some("languages"),
                    language_mode == LanguageMode::En,
                )
                .on_click(
                    cx.listener(|this, _, _, cx| this.set_language_mode(LanguageMode::En, cx)),
                ),
            );
        let language_row = div()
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
                    .min_w(px(300.))
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("界面语言")),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::muted())
                            .child(lang_desc),
                    ),
            )
            .child(language_chips);
        let appearance_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(14.))
            .w_full()
            .child(section_header(
                t("外观与语言"),
                t("主题与界面语言均可即时切换，并自动保存到配置文件"),
            ))
            .child(theme_row)
            .child(divider())
            .child(language_row);

        // ── Engines ──
        let mut profiles_grid = div().grid().grid_cols(2).gap(px(10.)).w_full();
        for (i, p) in self.config.profiles.iter().enumerate() {
            let active = p.id == active_id;
            let kind = p.kind;
            let kind_color = theme::engine_color(kind);
            let pid = p.id.clone();
            let pid_del = p.id.clone();
            let args_text = if p.args.is_empty() {
                tf!("{}  (无额外参数)", p.binary)
            } else {
                format!("{} {}", p.binary, p.args.join(" "))
            };
            let card = card_pad()
                .flex()
                .flex_col()
                .gap(px(10.))
                .min_w(px(0.))
                .bg(if active {
                    theme::accent_surface()
                } else {
                    theme::surface()
                })
                .border_color(if active {
                    kind_color.opacity(0.5)
                } else {
                    theme::border()
                })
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
                                                .child(crate::i18n::tr(&p.name).to_string()),
                                        )
                                        .child(pill(
                                            kind.display(),
                                            kind_color,
                                            kind_color.opacity(0.14),
                                        ))
                                        .when(active, |d| {
                                            d.child(pill_icon(
                                                "check",
                                                t("当前使用"),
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
                                        .child(tf!(
                                            "id: {} · {}",
                                            p.id,
                                            if p.enabled {
                                                t("已启用")
                                            } else {
                                                t("已停用")
                                            }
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
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(10.5))
                                .line_height(px(16.))
                                .text_color(theme::faint())
                                .child(match kind {
                                    EngineKind::Docker => t(
                                        "通过 docker CLI 调用，兼容 Docker Context 与远程守护进程",
                                    ),
                                    EngineKind::Podman => {
                                        t("通过 podman CLI 调用，原生支持 Pod 与 rootless 容器")
                                    }
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_none()
                                .gap(px(6.))
                                .when(!active, |d| {
                                    d.child(
                                        btn_secondary_sm(
                                            format!("profile-use-{i}"),
                                            Some("zap"),
                                            t("设为当前"),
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
                                        t("删除"),
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.remove_profile(pid_del.clone(), cx);
                                        },
                                    )),
                                ),
                        ),
                );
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
                        .text_color(theme::muted())
                        .child(icon("plus").size(px(19.)).text_color(theme::muted())),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(t("添加 Docker / Podman 连接")),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::faint())
                        .child(t("本地、远程 Context 或自定义二进制路径")),
                ),
        );
        let engines_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(section_header(
                t("引擎连接"),
                t("Whaler 通过官方 CLI 同时兼容 Docker 与 Podman；可配置多个连接并在侧边栏一键切换"),
            ))
            .child(profiles_grid);

        // ── Preferences ──
        let mut refresh_chips = div().flex().items_center().gap(px(6.)).flex_wrap();
        for (secs, label) in [
            (2u64, t("2 秒")),
            (5, t("5 秒")),
            (10, t("10 秒")),
            (30, t("30 秒")),
            (0, t("手动刷新")),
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
                            .child(t("自动刷新间隔")),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::muted())
                            .child(t("定期重新读取容器、镜像、资源统计与磁盘占用；执行变更任务时会自动让路，避免状态竞争")),
                    ),
            )
            .child(refresh_chips);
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
                            .child(t("键盘快捷键")),
                    )
                    .child(div().text_size(px(11.5)).text_color(theme::muted()).child(
                        t("输入框内使用 Enter 提交、Esc 取消；命令面板支持方向键选择与回车执行"),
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
                        t("命令面板"),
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
                        t("刷新"),
                    ))
                    .child(shortcut_l(&["Esc"], t("关闭浮层"))),
            );
        let prefs_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(14.))
            .w_full()
            .child(section_header(
                t("刷新与快捷键"),
                t("调整自动同步频率并查看常用快捷键"),
            ))
            .child(pref_row1)
            .child(divider())
            .child(pref_row2);

        // ── Presets ──
        let mut preset_rows = div().flex().flex_col().w_full();
        if self.config.presets.is_empty() {
            preset_rows = preset_rows.child(
                div()
                    .py(px(14.))
                    .text_size(px(12.))
                    .text_color(theme::faint())
                    .child(t(
                        "还没有启动模板。运行容器时勾选「保存为启动模板」即可在这里管理。",
                    )),
            );
        } else {
            for (i, p) in self.config.presets.iter().enumerate() {
                let spec = p.spec.clone();
                let pid = p.id.clone();
                let display_name = crate::i18n::tr(&p.name).to_string();
                let display_desc = if p.description.is_empty() {
                    p.spec.image.clone()
                } else {
                    crate::i18n::tr(&p.description).to_string()
                };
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
                                .child(icon("rocket").size(px(16.)).text_color(theme::accent())),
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
                                                .child(display_name),
                                        )
                                        .child(pill(
                                            if p.builtin {
                                                t("内置")
                                            } else {
                                                t("自定义")
                                            },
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
                                        .child(display_desc),
                                ),
                        )
                        .child(
                            btn_ghost_sm(format!("preset-use-{i}"), Some("play"), t("使用"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_run_modal(Some(spec.clone()), cx);
                                })),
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
                        t("快速启动模板"),
                        t("把常用镜像、端口、环境变量与数据卷保存为模板，一键填入运行面板；模板随配置持久化保存"),
                    ))
                    .child(
                        btn_secondary_sm("settings-new-template", Some("plus"), t("新建模板")).on_click(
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
                                    .child(t("Docker / Podman 双引擎桌面容器工作台 · 使用 Rust 与 GPUI 构建，支持 Linux、macOS 与 Windows")),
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
                        btn_secondary_sm("settings-copy-config", Some("copy"), t("复制路径")).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.copy_text(path_copy.clone(), t("配置文件路径"), cx);
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(18.))
                    .text_color(theme::faint())
                    .child(t("引擎连接、外观语言、自动刷新间隔与启动模板保存在此 JSON 文件中；Whaler 不会上传任何容器数据或凭据。容器操作均通过本机 Docker / Podman CLI 执行，并受当前用户权限约束。")),
            );

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(14.))
            .px(px(24.))
            .pt(px(20.))
            .pb(px(16.))
            .border_b_1()
            .border_color(theme::border())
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
                            .size(px(42.))
                            .rounded(px(12.))
                            .bg(theme::accent_soft())
                            .child(icon("settings").size(px(21.)).text_color(theme::accent())),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(t("设置")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme::muted())
                                    .child(t("引擎连接、外观语言、刷新策略与启动模板")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_none()
                    .child(
                        btn_primary("settings-add-profile", Some("plus"), t("添加连接")).on_click(
                            cx.listener(|this, _, _, cx| this.open_add_profile_modal(cx)),
                        ),
                    )
                    .child(
                        icon_btn("settings-close", "x", theme::muted(), theme::text())
                            .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
                    ),
            );

        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .px(px(24.))
            .py(px(14.))
            .border_t_1()
            .border_color(theme::border())
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme::faint())
                    .child(t("更改会立即生效并自动保存到配置文件")),
            )
            .child(
                btn_primary("settings-done", Some("check"), t("完成"))
                    .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
            );

        let panel = div()
            .id("settings-panel")
            .flex()
            .flex_col()
            .w(px(1040.))
            .max_w(relative(0.96))
            .max_h(relative(0.92))
            .rounded(px(18.))
            .bg(theme::surface())
            .border_1()
            .border_color(theme::border_hi())
            .shadow_lg()
            .overflow_hidden()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(header)
            .child(
                div()
                    .id("settings-scroll")
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(22.))
                    .py(px(18.))
                    .child(appearance_card)
                    .child(engines_card)
                    .child(prefs_card)
                    .child(presets_card)
                    .child(about_card),
            )
            .child(footer);

        div()
            .id("settings-overlay")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme::overlay())
            .p(px(24.))
            .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx)))
            .child(panel)
            .into_any_element()
    }
}
