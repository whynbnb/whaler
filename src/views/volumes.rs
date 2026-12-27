use crate::app::*;
use crate::assets::icon;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, div, px};

impl Whaler {
    pub(crate) fn render_volumes(&self, cx: &mut Context<Self>) -> AnyElement {
        let all = &self.snapshot.volumes;
        let q = self.query.trim().to_lowercase();
        let filtered: Vec<&crate::backend::models::Volume> = all
            .iter()
            .filter(|v| {
                if q.is_empty() {
                    return true;
                }
                let labels: String = v
                    .labels
                    .iter()
                    .map(|(k, val)| format!("{k}={val}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                let hay =
                    format!("{} {} {} {}", v.name, v.driver, v.mountpoint, labels).to_lowercase();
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
                    .child(format!("共 {} 个数据卷", all.len()))
                    .when(!q.is_empty(), |d| {
                        d.child(pill(
                            format!("筛选出 {} 个", filtered.len()),
                            theme::accent(),
                            theme::accent_soft(),
                        ))
                    }),
            )
            .child(self.render_search_box(cx));

        let content: AnyElement = if all.is_empty() {
            card()
                .flex()
                .flex_col()
                .items_center()
                .pb(px(12.))
                .child(empty_state(
                    "database",
                    theme::purple(),
                    "还没有数据卷",
                    "数据卷用于持久化数据库、上传文件与配置；运行容器时挂载，或点击「新建数据卷」创建",
                ))
                .child(
                    btn_primary("empty-new-volume", Some("plus"), "新建数据卷")
                        .on_click(cx.listener(|this, _, _, cx| this.open_create_volume_modal(cx))),
                )
                .into_any_element()
        } else if filtered.is_empty() {
            card()
                .child(empty_state(
                    "search",
                    theme::faint(),
                    "没有匹配的数据卷",
                    "尝试更换搜索关键字，或清空筛选条件",
                ))
                .into_any_element()
        } else {
            let mut grid = div().grid().grid_cols(3).gap(px(12.)).w_full();
            for (i, v) in filtered.iter().enumerate() {
                let v = *v;
                let open_vol = v.clone();
                let copy_mp = v.mountpoint.clone();
                let del_name = v.name.clone();
                let label_preview: Vec<String> = v
                    .labels
                    .iter()
                    .take(2)
                    .map(|(k, val)| format!("{k}={val}"))
                    .collect();
                let mut labels_row = div().flex().items_center().gap(px(5.)).flex_wrap();
                for l in &label_preview {
                    labels_row =
                        labels_row.child(pill(l.clone(), theme::faint(), theme::surface2()));
                }
                if v.labels.len() > label_preview.len() {
                    labels_row = labels_row.child(pill(
                        format!("+{}", v.labels.len() - label_preview.len()),
                        theme::faint(),
                        theme::surface2(),
                    ));
                }

                grid = grid.child(
                    card_pad()
                        .id(format!("volume-card-{i}"))
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .min_w(px(0.))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::surface2()).border_color(theme::border_hi()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_volume_drawer(open_vol.clone(), cx);
                        }))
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
                                        .child(icon("database").size(px(18.))),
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
                                                .text_size(px(12.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::text())
                                                .truncate()
                                                .child(v.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(10.5))
                                                .text_color(theme::faint())
                                                .child(format!(
                                                    "创建于 {}",
                                                    if v.created.is_empty() { "—" } else { &v.created }
                                                )),
                                        ),
                                )
                                .child(icon("chevron-right").size(px(15.)).text_color(theme::faint())),
                        )
                        .child(
                            div()
                                .w_full()
                                .px(px(9.))
                                .py(px(7.))
                                .rounded(px(8.))
                                .bg(theme::code_bg())
                                .border_1()
                                .border_color(theme::border())
                                .font_family(theme::FONT_MONO)
                                .text_size(px(10.))
                                .text_color(theme::faint())
                                .truncate()
                                .child(v.mountpoint.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .child(pill(
                                    if v.driver.is_empty() { "local".into() } else { v.driver.clone() },
                                    theme::blue(),
                                    theme::blue_soft(),
                                ))
                                .child(pill(
                                    if v.scope.is_empty() { "local".into() } else { v.scope.clone() },
                                    theme::muted(),
                                    theme::surface2(),
                                ))
                                .when(!label_preview.is_empty(), |d| d.child(labels_row)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .pt(px(2.))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(theme::faint())
                                        .child("点击卡片查看完整 Inspect 信息"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(2.))
                                        .child(
                                            icon_btn(format!("vol-copy-{i}"), "copy", theme::faint(), theme::text())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.copy_text(copy_mp.clone(), "数据卷挂载点", cx);
                                                })),
                                        )
                                        .child(
                                            icon_btn(format!("vol-delete-{i}"), "trash-2", theme::faint(), theme::red())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    let name = del_name.clone();
                                                    this.open_confirm(
                                                        ConfirmModal {
                                                            title: "删除数据卷".into(),
                                                            message: format!("确定要删除数据卷「{name}」吗？卷内的持久化数据将被永久删除，且无法恢复。"),
                                                            confirm_label: "删除数据卷".into(),
                                                            danger: true,
                                                            action: ConfirmAction::RemoveVolume { name },
                                                        },
                                                        cx,
                                                    );
                                                })),
                                        ),
                                ),
                        ),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .w_full()
                .child(grid)
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::faint())
                        .child("提示：正在被容器使用的数据卷无法删除；删除前请先停止并移除相关容器，或先备份数据。"),
                )
                .into_any_element()
        };

        div()
            .id("volumes-page")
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
