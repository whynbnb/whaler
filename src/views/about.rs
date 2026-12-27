use crate::APP_ID;
use crate::app::*;
use crate::assets::icon;
use crate::backend::config as cfg;
use crate::i18n::t;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{
    AnyElement, Context, FontWeight, div, linear_color_stop, linear_gradient, px, relative,
};

fn about_heading(title: &'static str) -> AnyElement {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::text())
        .child(title)
        .into_any_element()
}

fn feature_card(icon_name: &'static str, title: &'static str, desc: &'static str) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .min_w(px(0.))
        .p(px(12.))
        .rounded(px(11.))
        .bg(theme::surface2())
        .border_1()
        .border_color(theme::border())
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .size(px(30.))
                .rounded(px(9.))
                .bg(theme::accent_soft())
                .child(icon(icon_name).size(px(15.)).text_color(theme::accent())),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(17.))
                        .text_color(theme::muted())
                        .child(desc),
                ),
        )
        .into_any_element()
}

impl Whaler {
    pub(crate) fn render_about_modal(&self, cx: &mut Context<Self>) -> AnyElement {
        let config_path = cfg::config_path().to_string_lossy().to_string();
        let path_copy = config_path.clone();
        let upstream_url = crate::UPSTREAM_URL;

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
                    .child(brand_mark(44.))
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
                                    .child(t("关于 Whaler")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme::muted())
                                    .child(t("版本信息、项目地址与第三方许可")),
                            ),
                    ),
            )
            .child(
                icon_btn("about-close", "x", theme::muted(), theme::text())
                    .on_click(cx.listener(|this, _, _, cx| this.close_about(cx))),
            );

        let hero = div()
            .flex()
            .items_center()
            .gap(px(16.))
            .w_full()
            .p(px(18.))
            .rounded(px(14.))
            .border_1()
            .border_color(theme::hero_border())
            .bg(linear_gradient(
                108.,
                linear_color_stop(theme::hero_bg_start(), 0.),
                linear_color_stop(theme::hero_bg_end(), 1.),
            ))
            .child(brand_mark(76.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(5.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .flex_wrap()
                            .child(
                                div()
                                    .text_size(px(22.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child("Whaler"),
                            )
                            .child(pill(
                                format!("v{}", APP_VERSION),
                                theme::accent(),
                                theme::accent_soft(),
                            ))
                            .child(pill("GPUI 0.3", theme::accent(), theme::accent_soft()))
                            .child(pill("Rust", theme::muted(), theme::surface2())),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text())
                            .child(t("Docker / Podman 双引擎桌面容器工作台")),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(px(18.))
                            .text_color(theme::muted())
                            .child(t("使用 Rust 与 GPUI 构建，支持 Linux、macOS 与 Windows。在一个专注的工作区中管理容器、镜像、数据卷、网络、Compose 应用栈、Podman Pod、实时日志、内置终端、安全巡检、镜像更新雷达与资源清理。")),
                    ),
            );

        let upstream_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w_full()
            .child(about_heading(t("上游地址")))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .flex_wrap()
                    .child(
                        div()
                            .id("about-upstream-link")
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .flex_1()
                            .min_w(px(260.))
                            .cursor_pointer()
                            .on_click(cx.listener(|_this, _, _, cx| {
                                cx.open_url(crate::UPSTREAM_URL);
                            }))
                            .child(icon("globe").size(px(15.)).text_color(theme::accent()))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(12.))
                                    .text_color(theme::text())
                                    .child(upstream_url),
                            ),
                    )
                    .child(
                        btn_primary_sm(
                            "about-open-upstream",
                            Some("external-link"),
                            t("在浏览器中打开"),
                        )
                        .on_click(cx.listener(|_this, _, _, cx| {
                            cx.open_url(crate::UPSTREAM_URL);
                        })),
                    )
                    .child(
                        btn_secondary_sm("about-copy-upstream", Some("copy"), t("复制链接"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_text(upstream_url, t("上游地址"), cx);
                            })),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(17.))
                    .text_color(theme::faint())
                    .child(t("问题反馈、功能建议与源代码均托管在此仓库")),
            );

        let meta_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(2.))
            .w_full()
            .child(about_heading(t("版本与许可")))
            .child(info_row(t("版本"), format!("v{}", APP_VERSION), true))
            .child(info_row(t("应用标识"), APP_ID, true))
            .child(info_row(t("许可证"), "Apache-2.0", true))
            .child(info_row(
                t("运行平台"),
                t("Linux（已验证） · macOS / Windows（代码支持）"),
                false,
            ))
            .child(info_row(
                t("技术栈"),
                "Rust · GPUI 0.3 · Docker CLI · Podman CLI",
                false,
            ));

        let features = [
            (
                "zap",
                t("双引擎统一驾驶舱"),
                t("同时管理 Docker 与 Podman 本地及远程连接，按引擎隔离状态并自动重连"),
            ),
            (
                "container",
                t("容器全生命周期"),
                t("创建、启停、重启、批量操作、实时日志、容器内终端与 Inspect 配置查看"),
            ),
            (
                "refresh-cw",
                t("镜像与更新雷达"),
                t("拉取、标记、清理，并通过 Registry v2 摘要对比发现可更新镜像"),
            ),
            (
                "boxes",
                t("编排与资源管理"),
                t("Compose 应用栈、Podman Pod、数据卷、网络与磁盘占用清理中心"),
            ),
            (
                "shield-check",
                t("安全巡检"),
                t("离线静态规则引擎，对容器配置评分并给出加固建议"),
            ),
            (
                "sun",
                t("主题与多语言"),
                t("跟随系统 / 深色 / 浅色主题，以及跟随系统 / 简体中文 / English 界面"),
            ),
        ];
        let mut feature_grid = div().grid().grid_cols(2).gap(px(10.)).w_full();
        for (icon_name, title, desc) in features {
            feature_grid = feature_grid.child(feature_card(icon_name, title, desc));
        }
        let features_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w_full()
            .child(about_heading(t("核心特性")))
            .child(feature_grid);

        let config_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w_full()
            .child(about_heading(t("配置与数据")))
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
                            .min_w(px(260.))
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
                        btn_secondary_sm("about-copy-config", Some("copy"), t("复制路径"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_text(path_copy.clone(), t("配置文件路径"), cx);
                            })),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(17.))
                    .text_color(theme::faint())
                    .child(t("引擎连接、外观语言、自动刷新间隔与启动模板保存在此 JSON 文件中；Whaler 不会上传任何容器数据或凭据。容器操作均通过本机 Docker / Podman CLI 执行，并受当前用户权限约束。")),
            );

        let credits_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(2.))
            .w_full()
            .child(about_heading(t("第三方组件与致谢")))
            .child(info_row(t("界面框架"), "GPUI 0.3 — Apache-2.0", false))
            .child(info_row(
                t("图标"),
                "Lucide — ISC License · whale.svg adapted from Twemoji 1F433 — CC-BY 4.0",
                false,
            ))
            .child(info_row(
                t("字体"),
                "IBM Plex Sans · JetBrains Mono — SIL Open Font License 1.1",
                false,
            ))
            .child(info_row(
                t("应用图标与插画"),
                t("Whaler 专用自定义图形"),
                false,
            ))
            .child(
                div()
                    .pt(px(8.))
                    .mt(px(4.))
                    .border_t_1()
                    .border_color(theme::border())
                    .text_size(px(11.))
                    .line_height(px(17.))
                    .text_color(theme::faint())
                    .child(t(
                        "由 Vibe Coding 而成（DeepSeek V4.1 Flash 1214 / OpenCode / HITL）",
                    )),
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
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        icon("shield-check")
                            .size(px(14.))
                            .text_color(theme::faint()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::faint())
                            .child("© 2026 whynbnb · Apache-2.0"),
                    ),
            )
            .child(
                btn_primary("about-done", Some("check"), t("关闭"))
                    .on_click(cx.listener(|this, _, _, cx| this.close_about(cx))),
            );

        let panel = div()
            .id("about-panel")
            .flex()
            .flex_col()
            .w(px(760.))
            .max_w(relative(0.94))
            .max_h(relative(0.90))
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
                    .id("about-scroll")
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(22.))
                    .py(px(18.))
                    .child(hero)
                    .child(upstream_card)
                    .child(meta_card)
                    .child(features_card)
                    .child(config_card)
                    .child(credits_card),
            )
            .child(footer);

        div()
            .id("about-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme::overlay())
            .p(px(24.))
            .on_click(cx.listener(|this, _, _, cx| this.close_about(cx)))
            .child(panel)
            .into_any_element()
    }
}
