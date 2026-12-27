use crate::app::*;
use crate::assets::icon;
use crate::backend::audit::Severity;
use crate::backend::models::relative_from_epoch;
use crate::charts::score_ring;
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Rgba, div, px};

fn sev_color(s: Severity) -> Rgba {
    match s {
        Severity::High => theme::red(),
        Severity::Medium => theme::amber(),
        Severity::Low => theme::blue(),
    }
}

fn sev_soft(s: Severity) -> Rgba {
    sev_color(s).opacity(0.14)
}

fn audit_chip(
    id: &'static str,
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
        .h(px(32.))
        .px(px(11.))
        .rounded(px(8.))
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
    pub(crate) fn render_security(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(audit) = &self.audit else {
            let loading = self.audit_loading;
            let body = card_pad()
                .w(px(620.))
                .mt(px(20.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(58.))
                        .rounded(px(17.))
                        .bg(theme::green_soft())
                        .text_color(theme::green())
                        .mb(px(6.))
                        .child(icon(if loading { "loader-circle" } else { "shield-check" }).size(px(29.))),
                )
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .child(if loading {
                            tf!("正在检查 {} 个容器…", self.snapshot.containers.len())
                        } else {
                            t("还没有安全巡检报告").into()
                        }),
                )
                .child(
                    div()
                        .max_w(px(500.))
                        .text_size(px(12.5))
                        .line_height(px(20.))
                        .text_color(theme::muted())
                        .text_center()
                        .child(t("Whaler 会对每个容器执行 inspect，并离线分析特权模式、宿主机命名空间、危险 Capabilities、敏感挂载、root 用户、明文凭据、资源限制与端口暴露等风险项，生成 0–100 的配置安全评分。")),
                );
            let body = if loading {
                body
            } else {
                body.child(
                    div().mt(px(12.)).child(
                        btn_primary("audit-start", Some("shield-check"), t("开始安全巡检"))
                            .on_click(cx.listener(|this, _, _, cx| this.run_audit(cx))),
                    ),
                )
            };
            return div()
                .id("security-page")
                .size_full()
                .overflow_y_scroll()
                .child(div().flex().justify_center().p(px(26.)).child(body))
                .into_any_element();
        };

        let stale = audit.containers.len() != self.snapshot.containers.len()
            || audit.containers.iter().any(|ac| {
                !self.snapshot.containers.iter().any(|c| {
                    c.id == ac.container_id
                        || c.id.starts_with(&ac.container_id)
                        || ac.container_id.starts_with(&c.id)
                })
            });

        let filtered: Vec<&crate::backend::audit::Finding> = audit
            .findings
            .iter()
            .filter(|f| match self.audit_filter {
                AuditFilter::All => true,
                AuditFilter::High => f.severity == Severity::High,
                AuditFilter::Medium => f.severity == Severity::Medium,
                AuditFilter::Low => f.severity == Severity::Low,
            })
            .collect();
        let grade_color = theme::grade_color(audit.score);

        // Summary card
        let ring = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .size(px(142.))
            .child(score_ring(audit.score, grade_color))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(0.))
                    .child(
                        div()
                            .text_size(px(36.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .line_height(px(40.))
                            .child(audit.score.to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::faint())
                            .child(tf!("安全评分 · 等级 {}", audit.grade)),
                    ),
            );

        let mut meta_pills = div().flex().items_center().gap(px(7.)).flex_wrap();
        meta_pills = meta_pills
            .child(pill(
                audit.grade_label(),
                grade_color,
                grade_color.opacity(0.14),
            ))
            .child(pill(
                tf!("等级 {}", audit.grade),
                theme::text().opacity(0.9),
                theme::surface2(),
            ))
            .child(pill(
                tf!("已检查 {} 个容器", audit.containers.len()),
                theme::muted(),
                theme::surface2(),
            ))
            .child(pill(
                tf!("{} 巡检", relative_from_epoch(audit.scanned_at)),
                theme::faint(),
                theme::surface2(),
            ));
        if self.audit_errors > 0 {
            meta_pills = meta_pills.child(pill_icon(
                "triangle-alert",
                tf!("{} 个未检查", self.audit_errors),
                theme::amber(),
                theme::amber_soft(),
            ));
        }

        let sev_box = |sev: Severity, count: usize| -> AnyElement {
            let color = sev_color(sev);
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .p(px(11.))
                .px(px(13.))
                .rounded(px(12.))
                .bg(color.opacity(0.09))
                .border_1()
                .border_color(color.opacity(0.25))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_none()
                        .size(px(34.))
                        .rounded(px(9.))
                        .bg(color.opacity(0.16))
                        .text_color(color)
                        .child(
                            icon(match sev {
                                Severity::High => "shield-alert",
                                Severity::Medium => "triangle-alert",
                                Severity::Low => "info",
                            })
                            .size(px(17.)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(0.))
                        .child(
                            div()
                                .text_size(px(22.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(color)
                                .line_height(px(26.))
                                .child(count.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(theme::muted())
                                .child(tf!("{}风险项", sev.label())),
                        ),
                )
                .into_any_element()
        };

        let report_json = audit.to_json();
        let report_markdown = audit.to_markdown();
        let summary = card_pad()
            .flex()
            .flex_col()
            .gap(px(15.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(7.))
                    .w_full()
                    .child(
                        btn_secondary_sm(
                            "audit-copy-markdown",
                            Some("copy"),
                            t("复制 Markdown 报告"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_text(
                                report_markdown.clone(),
                                t("安全巡检报告"),
                                cx,
                            );
                        })),
                    )
                    .child(
                        btn_secondary_sm("audit-copy-json", Some("copy"), t("复制 JSON"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_text(report_json.clone(), t("安全巡检报告"), cx);
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(22.))
                    .flex_wrap()
                    .child(ring)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(280.))
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(t("容器配置安全评分")),
                            )
                            .child(meta_pills)
                            .child(
                                div()
                                    .max_w(px(680.))
                                    .text_size(px(12.))
                                    .line_height(px(19.))
                                    .text_color(theme::muted())
                                    .child(t("评分基于容器运行配置的离线启发式检查，侧重隔离、权限与凭据暴露面；它不扫描镜像内的 CVE 漏洞，建议与镜像扫描工具配合使用。每项发现都会给出可执行的加固建议。")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .w_full()
                    .child(sev_box(Severity::High, audit.high))
                    .child(sev_box(Severity::Medium, audit.medium))
                    .child(sev_box(Severity::Low, audit.low))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .p(px(11.))
                            .px(px(13.))
                            .rounded(px(12.))
                            .bg(theme::surface2().opacity(0.6))
                            .border_1()
                            .border_color(theme::border())
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_none()
                                    .size(px(34.))
                                    .rounded(px(9.))
                                    .bg(theme::accent_soft())
                                    .text_color(theme::accent())
                                    .child(icon("container").size(px(17.))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(22.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .line_height(px(26.))
                                            .child(audit.containers.len().to_string()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(theme::muted())
                                            .child(t("已扫描容器")),
                                    ),
                            ),
                    ),
            );

        // Stale banner
        let mut pre: Vec<AnyElement> = vec![];
        if stale {
            pre.push(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .w_full()
                    .px(px(13.))
                    .py(px(9.))
                    .rounded(px(11.))
                    .bg(theme::amber_soft())
                    .border_1()
                    .border_color(theme::amber().opacity(0.3))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .text_size(px(12.))
                            .text_color(theme::amber())
                            .child(icon("triangle-alert").size(px(15.)))
                            .child(t("容器列表自上次巡检后发生了变化，评分可能已过期")),
                    )
                    .child(
                        btn_secondary_sm("audit-stale-rescan", Some("rotate-cw"), t("重新巡检"))
                            .on_click(cx.listener(|this, _, _, cx| this.run_audit(cx))),
                    )
                    .into_any_element(),
            );
        }
        if self.audit_loading {
            pre.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .w_full()
                    .px(px(12.))
                    .py(px(9.))
                    .rounded(px(10.))
                    .bg(theme::blue_soft())
                    .text_color(theme::blue())
                    .text_size(px(12.))
                    .child(icon("loader-circle").size(px(15.)))
                    .child(t("正在重新巡检，完成后会自动更新评分…"))
                    .into_any_element(),
            );
        }

        // Risk ranking
        let mut rank_rows = div().flex().flex_col().gap(px(3.));
        if audit.containers.is_empty() {
            rank_rows = rank_rows.child(
                div()
                    .py(px(14.))
                    .text_size(px(12.))
                    .text_color(theme::faint())
                    .child(t("当前没有容器可供巡检")),
            );
        }
        for (i, ca) in audit.containers.iter().enumerate() {
            let color = match ca.score {
                90..=100 => theme::green(),
                75..=89 => theme::blue(),
                55..=74 => theme::amber(),
                35..=54 => theme::orange(),
                _ => theme::red(),
            };
            let open_id = ca.container_id.clone();
            rank_rows = rank_rows.child(
                div()
                    .id(format!("audit-rank-{i}"))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .p(px(7.))
                    .rounded(px(10.))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::surface2()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_container(open_id.clone(), ContainerTab::Overview, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .size(px(38.))
                            .rounded(px(10.))
                            .bg(color.opacity(0.13))
                            .text_color(color)
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(theme::FONT_MONO)
                            .child(ca.score.to_string()),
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
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .truncate()
                                    .child(ca.container_name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::faint())
                                    .truncate()
                                    .child(tf!("{} · {} 项问题", ca.image, ca.findings.len())),
                            ),
                    )
                    .child(
                        icon("chevron-right")
                            .size(px(15.))
                            .text_color(theme::faint()),
                    ),
            );
        }
        let ranking = card_pad()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w(px(304.))
            .flex_none()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("容器风险排行")),
                    )
                    .child(pill(t("按得分升序"), theme::faint(), theme::surface2())),
            )
            .child(rank_rows);

        // Findings
        let chips = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                audit_chip(
                    "audit-filter-all",
                    t("全部"),
                    audit.findings.len(),
                    self.audit_filter == AuditFilter::All,
                    theme::text(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.audit_filter = AuditFilter::All;
                    cx.notify();
                })),
            )
            .child(
                audit_chip(
                    "audit-filter-high",
                    t("高危"),
                    audit.high,
                    self.audit_filter == AuditFilter::High,
                    theme::red(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.audit_filter = AuditFilter::High;
                    cx.notify();
                })),
            )
            .child(
                audit_chip(
                    "audit-filter-medium",
                    t("中危"),
                    audit.medium,
                    self.audit_filter == AuditFilter::Medium,
                    theme::amber(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.audit_filter = AuditFilter::Medium;
                    cx.notify();
                })),
            )
            .child(
                audit_chip(
                    "audit-filter-low",
                    t("低危"),
                    audit.low,
                    self.audit_filter == AuditFilter::Low,
                    theme::blue(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.audit_filter = AuditFilter::Low;
                    cx.notify();
                })),
            );

        let mut findings_col = div().flex().flex_col().gap(px(9.)).w_full();
        if audit.findings.is_empty() {
            findings_col = findings_col.child(
                card_pad()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .py(px(34.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(52.))
                            .rounded(px(15.))
                            .bg(theme::green_soft())
                            .text_color(theme::green())
                            .child(icon("shield-check").size(px(26.))),
                    )
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("未发现安全风险项")),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::muted())
                            .child(t("当前容器的隔离、权限与凭据配置都很干净，请继续保持。")),
                    ),
            );
        } else if filtered.is_empty() {
            findings_col = findings_col.child(
                card_pad()
                    .py(px(28.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(t("当前筛选级别下没有风险项")),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::muted())
                            .child(t("切换到「全部」查看其他级别的发现")),
                    ),
            );
        }
        for (i, f) in filtered.iter().enumerate() {
            let color = sev_color(f.severity);
            let open_id = f.container_id.clone();
            let mut header = div()
                .flex()
                .items_center()
                .gap(px(8.))
                .flex_wrap()
                .child(pill(f.severity.label(), color, sev_soft(f.severity)))
                .child(pill(f.category.clone(), theme::muted(), theme::surface2()))
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .child(f.title.clone()),
                );
            header = header.child(
                div()
                    .id(format!("audit-open-container-{i}"))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(6.))
                    .bg(theme::surface2())
                    .cursor_pointer()
                    .text_size(px(10.5))
                    .font_family(theme::FONT_MONO)
                    .text_color(theme::accent())
                    .hover(|s| s.bg(theme::surface3()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.open_container(open_id.clone(), ContainerTab::Overview, cx);
                    }))
                    .child(icon("container").size(px(12.)))
                    .child(f.container_name.clone()),
            );
            findings_col = findings_col.child(
                card_pad()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .w_full()
                    .child(header)
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(19.))
                            .text_color(theme::muted())
                            .child(f.detail.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(8.))
                            .p(px(9.))
                            .px(px(11.))
                            .rounded(px(9.))
                            .bg(theme::code_bg())
                            .border_1()
                            .border_color(theme::border())
                            .child(
                                icon("shield-check")
                                    .size(px(14.))
                                    .text_color(theme::accent())
                                    .mt(px(2.)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(11.5))
                                    .line_height(px(18.))
                                    .text_color(theme::muted())
                                    .child(f.recommendation.clone()),
                            ),
                    ),
            );
        }
        let findings_panel = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .flex_1()
            .min_w(px(0.))
            .child(chips)
            .child(findings_col);

        div()
            .id("security-page")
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
                    .child(summary)
                    .children(pre)
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(14.))
                            .w_full()
                            .child(ranking)
                            .child(findings_panel),
                    ),
            )
            .into_any_element()
    }
}
