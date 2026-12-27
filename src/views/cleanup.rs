use crate::app::*;
use crate::assets::icon;
use crate::backend::models::format_bytes;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, Rgba, div, px};

fn df_bytes(sn: &crate::backend::models::Snapshot, kind: &str, reclaim: bool) -> u64 {
    sn.disk
        .iter()
        .find(|r| r.kind == kind)
        .map(|r| {
            if reclaim {
                r.reclaimable_bytes
            } else {
                r.size_bytes
            }
        })
        .unwrap_or(0)
}

impl Whaler {
    pub(crate) fn render_cleanup(&self, cx: &mut Context<Self>) -> AnyElement {
        let sn = &self.snapshot;
        let sel = self.cleanup_sel;
        let img_size = df_bytes(sn, "Images", false);
        let img_reclaim = df_bytes(sn, "Images", true);
        let ctr_size = df_bytes(sn, "Containers", false);
        let ctr_reclaim = df_bytes(sn, "Containers", true);
        let vol_size = df_bytes(sn, "Local Volumes", false);
        let vol_reclaim = df_bytes(sn, "Local Volumes", true);
        let cache_size = df_bytes(sn, "Build Cache", false);
        let cache_reclaim = df_bytes(sn, "Build Cache", true);

        let mut estimate = 0u64;
        if sel.containers {
            estimate += ctr_reclaim;
        }
        if sel.images_dangling || sel.images_unused {
            estimate += img_reclaim;
        }
        if sel.volumes {
            estimate += vol_reclaim;
        }
        if sel.build_cache {
            estimate += cache_reclaim;
        }
        let total_reclaim = img_reclaim + ctr_reclaim + vol_reclaim + cache_reclaim;
        let running_count = sn
            .containers
            .iter()
            .filter(|c| matches!(c.state.as_str(), "running" | "restarting" | "paused"))
            .count();
        let kinds = sel.kinds();
        let active_options = kinds.len();

        // ── Hero summary ──
        let hero = card_pad()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .w_full()
            .flex_wrap()
            .bg(gpui::linear_gradient(
                110.,
                gpui::linear_color_stop(theme::hero_bg_start(), 0.),
                gpui::linear_color_stop(theme::surface(), 1.),
            ))
            .border_color(theme::hero_border())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .min_w(px(0.))
                    .child(section_label(t("预计可回收空间 · 基于已选清理项")))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .flex_wrap()
                            .child(
                                div()
                                    .text_size(px(32.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::accent())
                                    .line_height(px(38.))
                                    .child(format_bytes(estimate)),
                            )
                            .child(pill(
                                tf!("已选 {} 项", active_options),
                                theme::accent(),
                                theme::accent_soft(),
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::muted())
                            .child(tf!("引擎报告总可回收 {} · 实际回收量以执行结果为准 · 当前有 {} 个容器处于活动状态", format_bytes(total_reclaim), running_count)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .flex_none()
                    .child(
                        btn_danger_ghost("cleanup-stop-all", Some("square"), t("停止全部容器"))
                            .on_click(cx.listener(|this, _, _, cx| this.ask_stop_all(cx))),
                    )
                    .child(
                        btn_primary("cleanup-run", Some("trash-2"), t("执行清理")).on_click(
                            cx.listener(|this, _, _, cx| {
                                let kinds = this.cleanup_sel.kinds();
                                this.ask_prune(kinds, cx);
                            }),
                        ),
                    ),
            );

        // ── Disk usage cards ──
        let df_cards = [
            (
                "Images",
                t("镜像"),
                "layers",
                theme::blue(),
                img_size,
                img_reclaim,
                t("未使用镜像与悬空层"),
            ),
            (
                "Containers",
                t("容器"),
                "container",
                theme::green(),
                ctr_size,
                ctr_reclaim,
                t("可写层占用（含已停止容器）"),
            ),
            (
                "Local Volumes",
                t("数据卷"),
                "database",
                theme::purple(),
                vol_size,
                vol_reclaim,
                t("未被挂载的数据卷"),
            ),
            (
                "Build Cache",
                t("构建缓存"),
                "hard-drive",
                theme::amber(),
                cache_size,
                cache_reclaim,
                t("BuildKit / Buildah 缓存"),
            ),
        ];
        let mut df_row = div().flex().items_stretch().gap(px(12.)).w_full();
        for (kind, label, ic, color, size, reclaim, note) in df_cards {
            let row = sn.disk.iter().find(|r| r.kind == kind);
            let total_count = row.map(|r| r.total_count).unwrap_or(0);
            let active = row.map(|r| r.active).unwrap_or(0);
            df_row = df_row.child(
                card_pad()
                    .flex()
                    .flex_col()
                    .gap(px(9.))
                    .flex_1()
                    .min_w(px(0.))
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
                                    .size(px(34.))
                                    .rounded(px(10.))
                                    .bg(color.opacity(0.13))
                                    .text_color(color)
                                    .child(icon(ic).size(px(17.))),
                            )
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
                                            .child(label),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(theme::faint())
                                            .truncate()
                                            .child(tf!("{} 个 · 活跃 {} 个", total_count, active)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(px(19.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(format_bytes(size)),
                            )
                            .child(pill(
                                tf!("可回收 {}", format_bytes(reclaim)),
                                if reclaim > 0 {
                                    theme::amber()
                                } else {
                                    theme::faint()
                                },
                                if reclaim > 0 {
                                    theme::amber_soft()
                                } else {
                                    theme::surface2()
                                },
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::faint())
                            .truncate()
                            .child(note),
                    ),
            );
        }

        // ── Options ──
        struct Opt {
            title: &'static str,
            desc: &'static str,
            icon: &'static str,
            color: Rgba,
            selected: bool,
            right: String,
        }
        let opts = [
            Opt {
                title: t("已停止容器"),
                desc: t("清理所有 exited / created 状态的容器及其可写层（container prune）"),
                icon: "container",
                color: theme::green(),
                selected: sel.containers,
                right: tf!("约 {}", format_bytes(ctr_reclaim)),
            },
            Opt {
                title: t("悬空镜像"),
                desc: t("清理没有标签且未被任何容器引用的镜像层（image prune）"),
                icon: "layers",
                color: theme::blue(),
                selected: sel.images_dangling,
                right: tf!("约 {}", format_bytes(img_reclaim)),
            },
            Opt {
                title: t("未使用镜像"),
                desc: t("清理所有未被容器使用的镜像（image prune -a），之后使用需重新拉取"),
                icon: "trash-2",
                color: theme::amber(),
                selected: sel.images_unused,
                right: tf!("含在镜像 {} 中", format_bytes(img_reclaim)),
            },
            Opt {
                title: t("未使用数据卷"),
                desc: t("清理未被任何容器挂载的数据卷（volume prune），卷内数据将永久丢失"),
                icon: "database",
                color: theme::purple(),
                selected: sel.volumes,
                right: tf!("约 {}", format_bytes(vol_reclaim)),
            },
            Opt {
                title: t("未使用网络"),
                desc: t("清理没有容器连接的自定义网络（network prune），内置网络不会被删除"),
                icon: "network",
                color: theme::amber(),
                selected: sel.networks,
                right: t("无直接空间统计").into(),
            },
            Opt {
                title: t("构建缓存"),
                desc: t("清理 BuildKit / Buildah 构建缓存（builder prune），下次构建会变慢"),
                icon: "hard-drive",
                color: theme::cyan(),
                selected: sel.build_cache,
                right: tf!("约 {}", format_bytes(cache_reclaim)),
            },
        ];
        let mut opt_grid = div().grid().grid_cols(2).gap(px(9.)).w_full();
        for (idx, o) in opts.iter().enumerate() {
            let card = div()
                .id(format!("cleanup-opt-{idx}"))
                .flex()
                .items_center()
                .gap(px(11.))
                .p(px(12.))
                .rounded(px(12.))
                .bg(theme::surface2().opacity(0.55))
                .border_1()
                .border_color(if o.selected {
                    theme::accent().opacity(0.38)
                } else {
                    theme::border()
                })
                .cursor_pointer()
                .hover(|s| s.bg(theme::surface2()).border_color(theme::border_hi()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let s = &mut this.cleanup_sel;
                    match idx {
                        0 => s.containers = !s.containers,
                        1 => s.images_dangling = !s.images_dangling,
                        2 => s.images_unused = !s.images_unused,
                        3 => s.volumes = !s.volumes,
                        4 => s.networks = !s.networks,
                        _ => s.build_cache = !s.build_cache,
                    }
                    cx.notify();
                }))
                .child(checkbox(format!("cleanup-check-{idx}"), o.selected))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_none()
                        .size(px(32.))
                        .rounded(px(9.))
                        .bg(o.color.opacity(0.12))
                        .text_color(o.color)
                        .child(icon(o.icon).size(px(16.))),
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
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text())
                                        .child(o.title),
                                )
                                .when(
                                    o.title == t("未使用镜像") || o.title == t("未使用数据卷"),
                                    |d| {
                                        d.child(pill(
                                            t("谨慎"),
                                            theme::amber(),
                                            theme::amber_soft(),
                                        ))
                                    },
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .line_height(px(16.5))
                                .text_color(theme::muted())
                                .child(o.desc),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(10.5))
                        .font_family(theme::FONT_MONO)
                        .text_color(if o.selected {
                            theme::accent()
                        } else {
                            theme::faint()
                        })
                        .child(o.right.clone()),
                );
            opt_grid = opt_grid.child(card);
        }

        let options_card = card_pad()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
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
                                    .child(t("选择要清理的资源")),
                            )
                            .child(div().text_size(px(11.5)).text_color(theme::muted()).child(
                                t("默认只勾选安全项；涉及数据删除的选项默认关闭，执行前还会二次确认"),
                            )),
                    )
                    .child(
                        div().flex().items_center().gap(px(7.)).child(
                            btn_ghost_sm("cleanup-select-safe", Some("shield-check"), t("恢复默认"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.cleanup_sel = CleanupSelection::default();
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .child(opt_grid);

        // ── Tips ──
        let tips = card_pad()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w_full()
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::text())
                    .child(t("清理前须知")),
            )
            .children([
                ("layers", theme::blue(), t("悬空镜像 vs 未使用镜像"), t("悬空镜像是没有标签的中间层；启用「未使用镜像」会进一步删除所有当前没有容器引用的镜像，之后需要重新拉取。")),
                ("database", theme::purple(), t("数据卷一旦删除无法恢复"), t("volume prune 会永久删除未挂载的数据卷。请先确认没有容器、备份任务或 Compose 项目仍依赖这些卷。")),
                ("info", theme::accent(), t("正在使用的资源不会被清理"), t("运行中的容器、被引用的镜像与已连接的网络会被引擎自动跳过；若清理失败，请查看活动日志中的引擎原始错误。")),
            ].map(|(ic, color, title, desc)| {
                div()
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .size(px(30.))
                            .rounded(px(9.))
                            .bg(color.opacity(0.12))
                            .text_color(color)
                            .child(icon(ic).size(px(15.))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .line_height(px(18.))
                                    .text_color(theme::muted())
                                    .child(desc),
                            ),
                    )
                    .into_any_element()
            }));

        div()
            .id("cleanup-page")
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
                    .child(df_row)
                    .child(options_card)
                    .child(tips),
            )
            .into_any_element()
    }
}
