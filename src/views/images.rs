use crate::app::*;
use crate::assets::icon;
use crate::backend::models::*;
use crate::backend::registry::UpdateStatus;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Rgba, div, px};

fn img_chip(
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
    pub(crate) fn render_images(&self, cx: &mut Context<Self>) -> AnyElement {
        let sn = &self.snapshot;
        let all = &sn.images;
        let q = self.query.trim().to_lowercase();
        let count_available = all
            .iter()
            .filter(|img| {
                self.updates
                    .get(&img.update_key())
                    .map(|r| r.status == UpdateStatus::UpdateAvailable)
                    .unwrap_or(false)
            })
            .count();
        let count_dangling = all.iter().filter(|i| i.is_dangling()).count();

        let filtered: Vec<&Image> = all
            .iter()
            .filter(|img| match self.image_filter {
                ImageFilter::All => true,
                ImageFilter::UpdatesAvailable => self
                    .updates
                    .get(&img.update_key())
                    .map(|r| r.status == UpdateStatus::UpdateAvailable)
                    .unwrap_or(false),
                ImageFilter::Dangling => img.is_dangling(),
            })
            .filter(|img| {
                if q.is_empty() {
                    return true;
                }
                let hay = format!("{} {} {} {}", img.repo, img.tag, img.id, img.reference())
                    .to_lowercase();
                q.split_whitespace().all(|t| hay.contains(t))
            })
            .collect();

        // Toolbar filters
        let mut chips = div().flex().items_center().gap(px(4.));
        for (f, label, count, color) in [
            (ImageFilter::All, t("全部镜像"), all.len(), theme::text()),
            (
                ImageFilter::UpdatesAvailable,
                t("可更新"),
                count_available,
                theme::amber(),
            ),
            (
                ImageFilter::Dangling,
                t("悬空镜像"),
                count_dangling,
                theme::faint(),
            ),
        ] {
            let active = self.image_filter == f;
            chips = chips.child(
                img_chip(
                    format!("image-filter-{}", label),
                    label,
                    count,
                    active,
                    color,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.image_filter = f;
                    cx.notify();
                })),
            );
        }
        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .flex_wrap()
            .w_full()
            .child(chips)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        btn_secondary_sm("images-search", Some("search"), t("搜索镜像")).on_click(
                            cx.listener(|this, _, _, cx| this.open_image_search_modal("", cx)),
                        ),
                    )
                    .child(
                        btn_secondary_sm("images-build", Some("package"), t("构建镜像")).on_click(
                            cx.listener(|this, _, _, cx| this.open_build_image_modal(None, cx)),
                        ),
                    )
                    .child(
                        btn_secondary_sm("images-load", Some("upload"), t("加载 tar"))
                            .on_click(cx.listener(|this, _, _, cx| this.open_load_image_modal(cx))),
                    )
                    .child(
                        btn_secondary_sm("images-registry", Some("lock"), t("仓库登录")).on_click(
                            cx.listener(|this, _, _, cx| this.open_registry_auth_modal(cx)),
                        ),
                    )
                    .child(self.render_search_box(cx)),
            );

        // Update radar banner
        let total_checked = self.updates.len();
        let up_to_date = self
            .updates
            .values()
            .filter(|r| r.status == UpdateStatus::UpToDate)
            .count();
        let local_only = self
            .updates
            .values()
            .filter(|r| r.status == UpdateStatus::LocalOnly)
            .count();
        let failed = self
            .updates
            .values()
            .filter(|r| r.status == UpdateStatus::Error)
            .count();
        let (radar_title, radar_sub) = if self.updates_scanning {
            (
                t("更新雷达正在扫描").to_string(),
                t("正在并发查询远程仓库的 manifest 摘要，请稍候…").to_string(),
            )
        } else if total_checked == 0 {
            (
                t("启用镜像更新雷达").to_string(),
                t("对比本地镜像摘要与远程仓库，发现可拉取的新版本；支持 Docker Hub、GHCR、Quay 等标准 Registry。")
                    .to_string(),
            )
        } else {
            (
                tf!("更新雷达 · {} 个可更新", count_available),
                tf!(
                    "已检查 {} 个 · 最新 {} · 仅本地 {} · 检查失败 {} · {}",
                    total_checked,
                    up_to_date,
                    local_only,
                    failed,
                    self.updates_last_scan
                        .map(|t| tf!("{} 完成", relative_from_epoch(t)))
                        .unwrap_or_default()
                ),
            )
        };
        let radar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(14.))
            .w_full()
            .p(px(13.))
            .px(px(15.))
            .rounded(px(13.))
            .bg(theme::accent_surface())
            .border_1()
            .border_color(theme::border())
            .child(
                div()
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
                            .size(px(36.))
                            .rounded(px(10.))
                            .bg(theme::amber_soft())
                            .text_color(theme::amber())
                            .child(
                                icon(if self.updates_scanning {
                                    "loader-circle"
                                } else {
                                    "refresh-cw"
                                })
                                .size(px(18.)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(radar_title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(theme::muted())
                                    .truncate()
                                    .child(radar_sub),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .flex_none()
                    .when(total_checked > 0 || self.updates_scanning, |d| {
                        d.child(
                            btn_ghost_sm(
                                "images-open-updates",
                                Some("chevron-right"),
                                t("更新中心"),
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| this.navigate(Page::Updates, cx)),
                            ),
                        )
                    })
                    .child(
                        btn_secondary_sm(
                            "images-radar-scan",
                            Some("refresh-cw"),
                            if self.updates_scanning {
                                t("扫描中…")
                            } else {
                                t("检查更新")
                            },
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.scan_updates(cx))),
                    ),
            );

        // Table
        let mut table = card().flex().flex_col().w_full().overflow_hidden();
        if all.is_empty() {
            table = table
                .child(empty_state(
                    "layers",
                    theme::blue(),
                    t("还没有本地镜像"),
                    t("拉取一个公共镜像，或运行容器时自动从远程仓库下载"),
                ))
                .child(
                    div().flex().justify_center().pb(px(26.)).child(
                        btn_primary("empty-pull-image", Some("download"), t("拉取第一个镜像"))
                            .on_click(cx.listener(|this, _, _, cx| this.open_pull_modal(None, cx))),
                    ),
                );
        } else if filtered.is_empty() {
            table = table.child(empty_state(
                "search",
                theme::faint(),
                t("没有匹配的镜像"),
                t("调整筛选条件或更换搜索关键字后重试"),
            ));
        } else {
            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .h(px(42.))
                    .px(px(16.))
                    .bg(theme::surface2().opacity(0.5))
                    .border_b_1()
                    .border_color(theme::border())
                    .child(div().w(px(36.)).flex_none())
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(190.))
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::faint())
                            .child(t("仓库 / 标签")),
                    )
                    .child(
                        div()
                            .w(px(104.))
                            .flex_none()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::faint())
                            .child(t("镜像 ID")),
                    )
                    .child(
                        div()
                            .w(px(78.))
                            .flex_none()
                            .text_right()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::faint())
                            .child(t("大小")),
                    )
                    .child(
                        div()
                            .w(px(82.))
                            .flex_none()
                            .text_right()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::faint())
                            .child(t("创建")),
                    )
                    .child(
                        div()
                            .w(px(124.))
                            .flex_none()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::faint())
                            .child(t("更新雷达")),
                    )
                    .child(
                        div()
                            .w(px(136.))
                            .flex_none()
                            .text_right()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::faint())
                            .child(t("操作")),
                    ),
            );
            for (i, img) in filtered.iter().enumerate() {
                let img = *img;
                let up = self.updates.get(&img.update_key());
                let created = img
                    .created_ts
                    .map(relative_from_epoch)
                    .unwrap_or_else(|| img.created.clone());
                let digest_text = match img.local_digest() {
                    Some(d) => format!("digest {}", short_id(&d)),
                    None => t("没有仓库摘要（本地构建）").into(),
                };
                let mut meta = div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(10.5))
                    .text_color(theme::faint())
                    .child(div().font_family(theme::FONT_MONO).child(digest_text));
                if img.containers > 0 {
                    meta = meta
                        .child(dot(theme::faint(), 3.))
                        .child(tf!("{} 个容器使用", img.containers));
                }
                let dangling = img.is_dangling();
                let open_image_row = img.clone();
                let open_image_btn = img.clone();
                let run_image = img.clone();
                let tag_source = if dangling {
                    img.id.clone()
                } else {
                    img.reference()
                };
                let tag_suggest = if dangling {
                    format!(
                        "myimage:{}",
                        &short_id(&img.id)[..6.min(short_id(&img.id).len())]
                    )
                } else {
                    format!(
                        "{}:custom",
                        img.repo.rsplit('/').next().unwrap_or(&img.repo)
                    )
                };
                let remove_target = if dangling {
                    img.id.clone()
                } else {
                    img.reference()
                };
                let remove_label = img.reference();
                let (status_el, _sub_msg) = match up {
                    Some(r) => match r.status {
                        UpdateStatus::UpToDate => (
                            pill_icon(
                                "circle-check",
                                t("已是最新"),
                                theme::green(),
                                theme::green_soft(),
                            ),
                            Some(r.message.clone()),
                        ),
                        UpdateStatus::UpdateAvailable => (
                            pill_icon(
                                "arrow-up-right",
                                t("有可用更新"),
                                theme::amber(),
                                theme::amber_soft(),
                            ),
                            Some(r.message.clone()),
                        ),
                        UpdateStatus::LocalOnly => (
                            pill(t("仅本地"), theme::faint(), theme::surface2()),
                            Some(r.message.clone()),
                        ),
                        UpdateStatus::Error => (
                            pill_icon(
                                "triangle-alert",
                                t("检查失败"),
                                theme::red(),
                                theme::red_soft(),
                            ),
                            Some(r.message.clone()),
                        ),
                    },
                    None => {
                        if self.updates_scanning {
                            (
                                pill_icon(
                                    "loader-circle",
                                    t("检查中"),
                                    theme::blue(),
                                    theme::blue_soft(),
                                ),
                                None,
                            )
                        } else {
                            (pill(t("未检查"), theme::faint(), theme::surface2()), None)
                        }
                    }
                };
                let update_key = img.update_key();
                let update_clone = self.updates.get(&update_key).cloned();
                let can_pull_update = update_clone
                    .as_ref()
                    .map(|r| r.status == UpdateStatus::UpdateAvailable)
                    .unwrap_or(false);

                let mut update_col = div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(3.))
                    .w(px(124.))
                    .flex_none()
                    .child(status_el);
                if can_pull_update {
                    let img_for_pull = img.clone();
                    update_col = update_col.child(
                        div().flex().child(
                            btn_soft_sm(
                                format!("image-pull-update-{i}"),
                                Some("download"),
                                t("拉取更新"),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.pull_single_update(&img_for_pull, cx);
                                },
                            )),
                        ),
                    );
                }

                table = table.child(
                    div()
                        .id(format!("image-row-{i}"))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .min_h(px(66.))
                        .px(px(16.))
                        .py(px(8.))
                        .border_b_1()
                        .border_color(theme::border().opacity(0.55))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::surface_hover()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_image_drawer(open_image_row.clone(), cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .size(px(36.))
                                .rounded(px(10.))
                                .bg(if dangling { theme::surface2() } else { theme::blue_soft() })
                                .text_color(if dangling { theme::faint() } else { theme::blue() })
                                .child(icon("layers").size(px(18.))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .flex_1()
                                .min_w(px(190.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(7.))
                                        .min_w(px(0.))
                                        .child(
                                            div()
                                                .min_w(px(0.))
                                                .truncate()
                                                .text_size(px(13.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::text())
                                                .child(if dangling { "<none>".to_string() } else { img.repo.clone() }),
                                        )
                                        .child(pill(
                                            if img.tag.is_empty() { "<none>".into() } else { img.tag.clone() },
                                            if dangling { theme::faint() } else { theme::blue() },
                                            if dangling { theme::surface2() } else { theme::blue_soft() },
                                        ))
                                        .when(img.containers > 0, |d| {
                                            d.child(pill(
                                                tf!("{} 容器", img.containers),
                                                theme::faint(),
                                                theme::surface2(),
                                            ))
                                        }),
                                    )
                                    .child(meta),
                        )
                        .child(
                            div()
                                .w(px(104.))
                                .flex_none()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(11.))
                                .text_color(theme::muted())
                                .child(img.short_id()),
                        )
                        .child(
                            div()
                                .w(px(78.))
                                .flex_none()
                                .text_right()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(11.5))
                                .text_color(theme::text().opacity(0.9))
                                .child(format_bytes(img.size_bytes)),
                        )
                        .child(
                            div()
                                .w(px(82.))
                                .flex_none()
                                .text_right()
                                .text_size(px(10.5))
                                .text_color(theme::faint())
                                .child(created),
                        )
                        .child(update_col)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap(px(1.))
                                .w(px(136.))
                                .flex_none()
                                .child(
                                    icon_btn(format!("image-run-{i}"), "play", theme::accent(), theme::accent())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            let reference = if run_image.is_dangling() {
                                                run_image.id.clone()
                                            } else {
                                                run_image.reference()
                                            };
                                            this.open_run_modal(
                                                Some(RunSpec { image: reference, ..Default::default() }),
                                                cx,
                                            );
                                        })),
                                )
                                .child(
                                    icon_btn(format!("image-inspect-{i}"), "file-text", theme::muted(), theme::text())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.open_image_drawer(open_image_btn.clone(), cx);
                                        })),
                                )
                                .child(
                                    icon_btn(format!("image-tag-{i}"), "tag", theme::muted(), theme::cyan())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.open_tag_modal(tag_source.clone(), tag_suggest.clone(), cx);
                                        })),
                                )
                                .child(
                                    icon_btn(format!("image-delete-{i}"), "trash-2", theme::muted(), theme::red())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            let target = remove_target.clone();
                                            let label = remove_label.clone();
                                            this.open_confirm(
                                                ConfirmModal {
                                                    title: t("删除镜像").into(),
                                                    message: tf!("确定要删除镜像「{}」吗？如果仍有容器基于它创建，删除可能会失败；已创建的容器不会被自动删除。", label),
                                                    confirm_label: t("删除镜像").into(),
                                                    danger: true,
                                                    action: ConfirmAction::RemoveImage { target, label },
                                                },
                                                cx,
                                            );
                                        })),
                                ),
                        ),
                );
            }
            let total_size: u64 = all.iter().map(|i| i.size_bytes).sum();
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
                        "共 {} 个镜像 · 总体积约 {} · 当前显示 {} 个",
                        all.len(),
                        format_bytes(total_size),
                        filtered.len()
                    ))
                    .child(t(
                        "提示：相同镜像 ID 的不同标签共享存储层，体积可能重复计算",
                    )),
            );
        }

        div()
            .id("images-page")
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
                    .child(radar)
                    .child(table),
            )
            .into_any_element()
    }
}
