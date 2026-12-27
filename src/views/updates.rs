use crate::app::*;
use crate::assets::icon;
use crate::backend::models::{Image, format_bytes, humanize_epoch, relative_from_epoch, short_id};
use crate::backend::registry::UpdateStatus;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, Rgba, div, px};

fn stat(count: usize, label: &'static str, icon_name: &'static str, color: Rgba) -> AnyElement {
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
                .gap(px(1.))
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(23.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .line_height(px(27.))
                        .child(count.to_string()),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::muted())
                        .truncate()
                        .child(label),
                ),
        )
        .into_any_element()
}

impl Whaler {
    fn update_entry<'a>(
        &'a self,
        img: &Image,
    ) -> Option<&'a crate::backend::registry::UpdateResult> {
        self.updates.get(&img.update_key())
    }

    pub(crate) fn render_updates(&self, cx: &mut Context<Self>) -> AnyElement {
        let sn = &self.snapshot;
        let all = &sn.images;
        let available: Vec<&Image> = all
            .iter()
            .filter(|img| {
                self.update_entry(img)
                    .map(|r| r.status == UpdateStatus::UpdateAvailable)
                    .unwrap_or(false)
            })
            .collect();
        let up_to_date = all
            .iter()
            .filter(|img| {
                self.update_entry(img)
                    .map(|r| r.status == UpdateStatus::UpToDate)
                    .unwrap_or(false)
            })
            .count();
        let local_only = all
            .iter()
            .filter(|img| {
                self.update_entry(img)
                    .map(|r| r.status == UpdateStatus::LocalOnly)
                    .unwrap_or(false)
            })
            .count();
        let failed = all
            .iter()
            .filter(|img| {
                self.update_entry(img)
                    .map(|r| r.status == UpdateStatus::Error)
                    .unwrap_or(false)
            })
            .count();
        let checked = self.updates.len();
        let selected_count = available.len();

        // Empty / intro state
        if checked == 0 && !self.updates_scanning && self.updates_last_scan.is_none() {
            let mut steps = div().grid().grid_cols(3).gap(px(10.)).w_full().mt(px(10.));
            for (n, title, desc) in [
                (
                    "01",
                    t("读取本地摘要"),
                    t(
                        "从 docker / podman images 获取每个镜像的仓库摘要（sha256）。没有摘要的本地构建镜像会被标记为「仅本地」。",
                    ),
                ),
                (
                    "02",
                    t("查询远程 Manifest"),
                    t(
                        "并发访问标准 Registry v2 API（Docker Hub、GHCR、Quay、私有仓库等），自动完成 Bearer / Basic 认证并读取最新摘要；需要认证的仓库会复用 docker / podman login 保存在本机的凭据。",
                    ),
                ),
                (
                    "03",
                    t("对比并给出建议"),
                    t(
                        "摘要一致即最新；不一致则提示有可用更新，并支持一键拉取单个或全部更新。检查过程只读，不会改动本地镜像。",
                    ),
                ),
            ] {
                steps = steps.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(5.))
                        .p(px(12.))
                        .rounded(px(11.))
                        .bg(theme::surface2().opacity(0.55))
                        .border_1()
                        .border_color(theme::border())
                        .child(
                            div()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::amber())
                                .child(n),
                        )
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
                );
            }
            let body = card_pad()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.))
                .child(empty_state(
                    "refresh-cw",
                    theme::amber(),
                    t("镜像更新雷达"),
                    t("对比本地镜像与远程仓库的最新摘要，提前发现可拉取的安全更新与版本迭代"),
                ))
                .child(steps)
                .child(
                    div().mt(px(14.)).child(
                        btn_primary("updates-start-scan", Some("refresh-cw"), t("开始检查更新"))
                            .on_click(cx.listener(|this, _, _, cx| this.scan_updates(cx))),
                    ),
                );
            return div()
                .id("updates-page")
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
                        .child(body),
                )
                .into_any_element();
        }

        let mut children: Vec<AnyElement> = vec![];

        // Scanning banner
        if self.updates_scanning {
            children.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .w_full()
                    .p(px(12.))
                    .px(px(14.))
                    .rounded(px(12.))
                    .bg(theme::blue_soft())
                    .border_1()
                    .border_color(theme::blue().opacity(0.25))
                    .text_size(px(12.))
                    .text_color(theme::blue())
                    .child(icon("loader-circle").size(px(16.)))
                    .child(tf!("正在并发检查 {} 个镜像，部分仓库可能因网络或限流而超时（单个请求最长 7 秒）…", all.len()))
                    .into_any_element(),
            );
        }

        // Summary
        children.push(
            card_pad()
                .flex()
                .flex_col()
                .gap(px(11.))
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
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text())
                                        .child(if available.is_empty() {
                                            t("所有镜像均为最新（或无法比较）").to_string()
                                        } else {
                                            tf!("发现 {} 个可更新的镜像", available.len())
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(theme::muted())
                                        .child(tf!("上次检查：{} · 只读对比本地与远程仓库摘要，不会修改本地镜像", self.updates_last_scan
                                                .map(|t| format!("{} ({})", relative_from_epoch(t), humanize_epoch(t)))
                                                .unwrap_or_else(|| "—".into()))),
                                ),
                        )
                        .when(selected_count > 0, |d| {
                            d.child(
                                btn_primary("updates-pull-all", Some("download"), tf!("全部拉取 ({})", selected_count))
                                    .on_click(cx.listener(|this, _, _, cx| this.ask_pull_all_updates(cx))),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_stretch()
                        .gap(px(10.))
                        .w_full()
                        .child(stat(selected_count, t("可更新"), "arrow-up-right", theme::amber()))
                        .child(stat(up_to_date, t("已是最新"), "circle-check", theme::green()))
                        .child(stat(local_only, t("仅本地（无法比较）"), "hard-drive", theme::faint()))
                        .child(stat(failed, t("检查失败"), "triangle-alert", theme::red())),
                )
                .into_any_element(),
        );

        // Results table
        let mut table = card().flex().flex_col().w_full().overflow_hidden();
        table = table.child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(40.))
                .px(px(16.))
                .bg(theme::surface2().opacity(0.5))
                .border_b_1()
                .border_color(theme::border())
                .child(
                    div()
                        .flex_1()
                        .min_w(px(190.))
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::faint())
                        .child(t("镜像")),
                )
                .child(
                    div()
                        .w(px(104.))
                        .flex_none()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::faint())
                        .child(t("本地摘要")),
                )
                .child(div().w(px(22.)).flex_none())
                .child(
                    div()
                        .w(px(104.))
                        .flex_none()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::faint())
                        .child(t("远程摘要")),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(190.))
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::faint())
                        .child(t("检查结果")),
                )
                .child(
                    div()
                        .w(px(96.))
                        .flex_none()
                        .text_right()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::faint())
                        .child(t("操作")),
                ),
        );
        if all.is_empty() {
            table = table.child(empty_state(
                "layers",
                theme::faint(),
                t("没有镜像"),
                t("先拉取一个镜像再运行更新检查"),
            ));
        }
        for (i, img) in all.iter().enumerate() {
            let up = self.update_entry(img);
            let local_digest = img
                .local_digest()
                .map(|d| short_id(&d))
                .unwrap_or_else(|| "—".into());
            let remote_digest = up
                .and_then(|r| r.remote_digest.clone())
                .map(|d| short_id(&d))
                .unwrap_or_else(|| "—".into());
            let (pill_el, msg, msg_color) = match up {
                Some(r) => match r.status {
                    UpdateStatus::UpToDate => (
                        pill_icon(
                            "circle-check",
                            t("已是最新"),
                            theme::green(),
                            theme::green_soft(),
                        ),
                        r.message.clone(),
                        theme::muted(),
                    ),
                    UpdateStatus::UpdateAvailable => (
                        pill_icon(
                            "arrow-up-right",
                            t("有可用更新"),
                            theme::amber(),
                            theme::amber_soft(),
                        ),
                        r.message.clone(),
                        theme::amber().opacity(0.9),
                    ),
                    UpdateStatus::LocalOnly => (
                        pill(t("仅本地"), theme::faint(), theme::surface2()),
                        r.message.clone(),
                        theme::faint(),
                    ),
                    UpdateStatus::Error => (
                        pill_icon(
                            "triangle-alert",
                            t("检查失败"),
                            theme::red(),
                            theme::red_soft(),
                        ),
                        r.message.clone(),
                        theme::red().opacity(0.9),
                    ),
                },
                None => (
                    pill(t("待检查"), theme::faint(), theme::surface2()),
                    t("尚未检查此镜像，点击右侧「检查」重试").into(),
                    theme::faint(),
                ),
            };
            let img_pull = (*img).clone();
            let img_check = (*img).clone();
            let mut action = div()
                .flex()
                .items_center()
                .justify_end()
                .w(px(96.))
                .flex_none();
            if up
                .map(|r| r.status == UpdateStatus::UpdateAvailable)
                .unwrap_or(false)
            {
                action = action.child(
                    btn_primary_sm(format!("update-pull-{i}"), Some("download"), t("拉取更新"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.pull_single_update(&img_pull, cx);
                        })),
                );
            } else if up.is_none() || up.map(|r| r.status == UpdateStatus::Error).unwrap_or(false) {
                action = action.child(
                    btn_secondary_sm(
                        format!("update-recheck-{i}"),
                        Some("rotate-cw"),
                        if up.is_none() {
                            t("检查")
                        } else {
                            t("重试")
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.recheck_single_update(&img_check, cx);
                    })),
                );
            } else if up
                .map(|r| r.status == UpdateStatus::UpToDate)
                .unwrap_or(false)
            {
                action = action.child(icon("check").size(px(16.)).text_color(theme::green()));
            } else {
                action = action.child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::faint())
                        .child("—"),
                );
            }

            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .min_h(px(68.))
                    .px(px(16.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(theme::border().opacity(0.55))
                    .hover(|s| s.bg(theme::surface_hover()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .flex_1()
                            .min_w(px(190.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_none()
                                    .size(px(34.))
                                    .rounded(px(9.))
                                    .bg(if img.is_dangling() {
                                        theme::surface2()
                                    } else {
                                        theme::blue_soft()
                                    })
                                    .text_color(if img.is_dangling() {
                                        theme::faint()
                                    } else {
                                        theme::blue()
                                    })
                                    .child(icon("layers").size(px(17.))),
                            )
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
                                                    .text_size(px(12.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme::text())
                                                    .child(img.reference()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .font_family(theme::FONT_MONO)
                                            .text_color(theme::faint())
                                            .truncate()
                                            .child(format!(
                                                "{} · {} · {}",
                                                short_id(&img.id),
                                                format_bytes(img.size_bytes),
                                                img.created_ts
                                                    .map(relative_from_epoch)
                                                    .unwrap_or_else(|| img.created.clone())
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w(px(104.))
                            .flex_none()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(theme::muted())
                            .truncate()
                            .child(local_digest),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(22.))
                            .flex_none()
                            .text_color(theme::faint())
                            .child(icon("chevron-right").size(px(14.))),
                    )
                    .child(
                        div()
                            .w(px(104.))
                            .flex_none()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(
                                if up
                                    .map(|r| r.status == UpdateStatus::UpdateAvailable)
                                    .unwrap_or(false)
                                {
                                    theme::amber()
                                } else {
                                    theme::muted()
                                },
                            )
                            .truncate()
                            .child(remote_digest),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(3.))
                            .flex_1()
                            .min_w(px(190.))
                            .child(pill_el)
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .line_height(px(15.))
                                    .text_color(msg_color)
                                    .truncate()
                                    .child(msg),
                            ),
                    )
                    .child(action),
            );
        }
        table = table.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .px(px(16.))
                .py(px(11.))
                .text_size(px(11.))
                .text_color(theme::faint())
                .child(tf!("共 {} 个镜像 · 已检查 {} 个", all.len(), checked))
                .child(t(
                    "拉取更新后需重新创建容器才会使用新镜像；仅本地镜像没有远程仓库摘要，无法比较",
                )),
        );
        children.push(table.into_any_element());

        div()
            .id("updates-page")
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
                    .children(children),
            )
            .into_any_element()
    }
}
