use crate::app::*;
use crate::assets::icon;
use crate::backend::models::{EngineKind, short_id};
use crate::i18n::t;
use crate::tf;
use crate::theme;
use crate::widgets::*;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Rgba, Stateful, div, px};

fn nav_label(text: &'static str) -> AnyElement {
    div()
        .px(px(10.))
        .pt(px(14.))
        .pb(px(6.))
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::faint())
        .font_family(theme::FONT_SANS)
        .child(text)
        .into_any_element()
}

fn tiny_badge(text: impl Into<String>, fg: Rgba, bg: Rgba) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .h(px(19.))
        .px(px(6.))
        .rounded(px(6.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .font_family(theme::FONT_MONO)
        .child(text.into())
        .into_any_element()
}

impl Whaler {
    fn nav_item(
        &self,
        page: Page,
        badge: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = self.page == page;
        let mut item = div()
            .id(format!("nav-{}", page.nav_id()))
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(38.))
            .px(px(10.))
            .rounded(px(9.))
            .cursor_pointer()
            .font_family(theme::FONT_SANS)
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_size(px(13.));
        if active {
            item = item
                .bg(theme::nav_active_bg())
                .text_color(theme::accent())
                .border_1()
                .border_color(theme::nav_active_border());
        } else {
            item = item
                .text_color(theme::muted())
                .border_1()
                .border_color(gpui::transparent_black())
                .hover(|s| s.bg(theme::surface()).text_color(theme::text()));
        }
        item = item
            .child(icon(page.icon()).size(px(17.)).text_color(if active {
                theme::accent()
            } else {
                theme::muted()
            }))
            .child(div().flex_1().min_w(px(0.)).truncate().child(page.title()));
        if let Some(b) = badge {
            item = item.child(b);
        }
        item.on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)))
    }

    fn settings_nav_item(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let active = self.settings_open;
        let mut item = div()
            .id("nav-settings-popup")
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(38.))
            .px(px(10.))
            .rounded(px(9.))
            .cursor_pointer()
            .font_family(theme::FONT_SANS)
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_size(px(13.));
        if active {
            item = item
                .bg(theme::nav_active_bg())
                .text_color(theme::accent())
                .border_1()
                .border_color(theme::nav_active_border());
        } else {
            item = item
                .text_color(theme::muted())
                .border_1()
                .border_color(gpui::transparent_black())
                .hover(|s| s.bg(theme::surface()).text_color(theme::text()));
        }
        item.child(icon("settings").size(px(17.)).text_color(if active {
            theme::accent()
        } else {
            theme::muted()
        }))
        .child(div().flex_1().min_w(px(0.)).truncate().child(t("设置")))
        .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx)))
    }

    fn render_engine_switcher(&self, cx: &mut Context<Self>) -> AnyElement {
        let profile = self.config.active().cloned();
        let online = self.snapshot.info.connected;
        let (name, kind, version) = match &profile {
            Some(p) => (p.name.clone(), p.kind, self.snapshot.info.version.clone()),
            None => (t("未配置引擎").into(), EngineKind::Docker, String::new()),
        };
        let sub = match (&profile, online) {
            (Some(p), true) => {
                if version.is_empty() {
                    tf!("{} · 已连接", p.kind.display())
                } else {
                    format!("{} {}", p.kind.display(), version)
                }
            }
            (Some(p), false) => tf!("{} · 未连接", p.kind.display()),
            (None, _) => t("点击添加连接").into(),
        };
        let dot_color = if online { theme::green() } else { theme::red() };
        let open = self.engine_menu_open;

        let card = div()
            .id("engine-switcher")
            .relative()
            .flex()
            .items_center()
            .gap(px(10.))
            .p(px(10.))
            .rounded(px(12.))
            .bg(theme::surface())
            .border_1()
            .border_color(if open {
                theme::border_hi()
            } else {
                theme::border()
            })
            .cursor_pointer()
            .hover(|s| s.bg(theme::surface2()).border_color(theme::border_hi()))
            .on_click(cx.listener(|this, _, _, cx| {
                this.engine_menu_open = !this.engine_menu_open;
                cx.notify();
            }))
            .child(kind_tile(kind, 34.))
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
                            .child(dot(dot_color, 6.))
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .truncate()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(name),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::faint())
                            .truncate()
                            .child(sub),
                    ),
            )
            .child(
                icon("chevron-down")
                    .size(px(15.))
                    .text_color(theme::faint()),
            );

        card.into_any_element()
    }

    pub(crate) fn render_engine_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let active_id = self.active_profile_id();
        let online = self.snapshot.info.connected;
        let mut menu = div()
            .id("engine-menu")
            .absolute()
            .left(px(14.))
            .top(px(128.))
            .w(px(244.))
            .p(px(6.))
            .rounded(px(12.))
            .bg(theme::surface2())
            .border_1()
            .border_color(theme::border_hi())
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(2.))
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px(px(8.))
                    .pt(px(4.))
                    .pb(px(4.))
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::faint())
                    .child(t("引擎连接")),
            );
        for p in &self.config.profiles {
            let active = p.id == active_id;
            let pid = p.id.clone();
            let is_online = active && online;
            let mut row = div()
                .id(format!("engine-option-{}", p.id))
                .flex()
                .items_center()
                .gap(px(9.))
                .px(px(8.))
                .py(px(7.))
                .rounded(px(8.))
                .cursor_pointer()
                .hover(|s| s.bg(theme::surface3()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.switch_profile(pid.clone(), cx);
                }))
                .child(kind_tile(p.kind, 26.))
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
                                .child(p.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(theme::faint())
                                .truncate()
                                .child(format!("{} · {}", p.kind.display(), p.binary)),
                        ),
                );
            if active {
                row = row.child(dot(
                    if is_online {
                        theme::green()
                    } else {
                        theme::red()
                    },
                    6.,
                ));
            }
            menu = menu.child(row);
        }
        menu = menu
            .child(div().h(px(1.)).w_full().bg(theme::border()).my(px(4.)))
            .child(
                div()
                    .id("engine-menu-settings")
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .px(px(8.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .text_color(theme::muted())
                    .hover(|s| s.bg(theme::surface3()).text_color(theme::text()))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.engine_menu_open = false;
                        this.open_settings(cx);
                    }))
                    .child(icon("settings").size(px(15.)).text_color(theme::muted()))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(t("管理引擎连接…")),
                    ),
            );
        div()
            .id("engine-menu-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .on_click(cx.listener(|this, _, _, cx| {
                this.engine_menu_open = false;
                cx.notify();
            }))
            .child(menu)
            .into_any_element()
    }

    pub(crate) fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let sn = &self.snapshot;
        let running = sn.containers.iter().filter(|c| c.is_running()).count();
        let total = sn.containers.len();
        let supports_pods = self
            .config
            .active()
            .map(|p| p.kind.supports_pods())
            .unwrap_or(false);

        let mut primary_nav: Vec<AnyElement> = vec![];
        for page in Page::PRIMARY_NAV {
            if page == Page::Pods && !supports_pods {
                continue;
            }
            let badge = match page {
                Page::Containers => {
                    let (fg, bg) = if running > 0 {
                        (theme::green(), theme::green_soft())
                    } else {
                        (theme::faint(), theme::surface2())
                    };
                    Some(tiny_badge(format!("{running}/{total}"), fg, bg))
                }
                Page::Images => Some(tiny_badge(
                    sn.images.len().to_string(),
                    theme::muted(),
                    theme::surface2(),
                )),
                Page::Volumes => Some(tiny_badge(
                    sn.volumes.len().to_string(),
                    theme::muted(),
                    theme::surface2(),
                )),
                Page::Networks => Some(tiny_badge(
                    sn.networks.len().to_string(),
                    theme::muted(),
                    theme::surface2(),
                )),
                Page::Stacks => {
                    let n = crate::views::stacks::stack_names(&sn.containers).len();
                    if n > 0 {
                        Some(tiny_badge(n.to_string(), theme::muted(), theme::surface2()))
                    } else {
                        None
                    }
                }
                Page::Pods => Some(tiny_badge(
                    sn.pods.len().to_string(),
                    theme::purple(),
                    theme::purple_soft(),
                )),
                _ => None,
            };
            primary_nav.push(self.nav_item(page, badge, cx).into_any_element());
        }

        let mut insight_nav: Vec<AnyElement> = vec![];
        for page in Page::INSIGHT_NAV {
            let badge = match page {
                Page::Security => self.audit.as_ref().map(|a| {
                    tiny_badge(
                        a.grade.clone(),
                        theme::grade_color(a.score),
                        theme::grade_color(a.score).opacity(0.14),
                    )
                }),
                Page::Updates => {
                    let available = self
                        .snapshot
                        .images
                        .iter()
                        .filter(|img| {
                            self.updates
                                .get(&img.update_key())
                                .map(|r| {
                                    r.status
                                        == crate::backend::registry::UpdateStatus::UpdateAvailable
                                })
                                .unwrap_or(false)
                        })
                        .count();
                    if available > 0 {
                        Some(tiny_badge(
                            available.to_string(),
                            theme::amber(),
                            theme::amber_soft(),
                        ))
                    } else {
                        None
                    }
                }
                Page::Events => {
                    if self.events_following {
                        Some(dot(theme::green(), 6.).into_any_element())
                    } else {
                        None
                    }
                }
                _ => None,
            };
            insight_nav.push(self.nav_item(page, badge, cx).into_any_element());
        }

        let active_profile = self.config.active().cloned();
        let online = self.snapshot.info.connected;
        let footer_title = active_profile
            .as_ref()
            .map(|p| p.name.clone())
            .unwrap_or_else(|| t("未配置引擎").into());
        let footer_sub = if online {
            tf!("已连接 · v{}", self.snapshot.info.version)
        } else if self.refreshing || self.loading {
            t("正在连接…").into()
        } else {
            t("离线 · 点击查看设置").into()
        };
        let footer_dot = if online {
            theme::green()
        } else if self.loading || self.refreshing {
            theme::amber()
        } else {
            theme::red()
        };

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(232.))
            .h_full()
            .bg(theme::sidebar())
            .border_r_1()
            .border_color(theme::border())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .h(px(70.))
                    .px(px(19.))
                    .flex_none()
                    .child(brand_mark(34.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(19.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child("Whaler"),
                            )
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::faint())
                                    .child("CONTAINER COCKPIT"),
                            ),
                    ),
            )
            .child(
                div()
                    .px(px(14.))
                    .pb(px(6.))
                    .flex_none()
                    .child(self.render_engine_switcher(cx)),
            )
            .child(
                div()
                    .id("sidebar-scroll")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .px(px(12.))
                    .pb(px(8.))
                    .child(nav_label(t("工作区")))
                    .children(primary_nav)
                    .child(nav_label(t("洞察与工具")))
                    .children(insight_nav)
                    .child(nav_label(t("偏好")))
                    .child(self.settings_nav_item(cx)),
            )
            .child(
                div().flex_none().px(px(14.)).pb(px(14.)).pt(px(8.)).child(
                    div()
                        .id("sidebar-footer")
                        .flex()
                        .items_center()
                        .gap(px(9.))
                        .p(px(10.))
                        .rounded(px(11.))
                        .bg(theme::surface().opacity(0.7))
                        .border_1()
                        .border_color(theme::border())
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::surface2()))
                        .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx)))
                        .child(dot(footer_dot, 7.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text())
                                        .truncate()
                                        .child(footer_title),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(theme::faint())
                                        .truncate()
                                        .child(footer_sub),
                                ),
                        )
                        .child(icon("settings").size(px(14.)).text_color(theme::faint())),
                ),
            )
            .into_any_element()
    }

    pub(crate) fn render_search_box(&self, cx: &mut Context<Self>) -> AnyElement {
        let has_query = !self.query.is_empty();
        div()
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(36.))
            .w(px(268.))
            .pl(px(11.))
            .pr(px(4.))
            .rounded(px(9.))
            .bg(theme::surface())
            .border_1()
            .border_color(if has_query {
                theme::border_hi()
            } else {
                theme::border()
            })
            .text_color(theme::text())
            .font_family(theme::FONT_SANS)
            .text_size(px(12.5))
            .child(icon("search").size(px(15.)).text_color(theme::faint()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .child(self.search_input.clone()),
            )
            .when(has_query, |d| {
                d.child(
                    icon_btn("search-clear", "x", theme::faint(), theme::text())
                        .size(px(26.))
                        .on_click(cx.listener(|this, _, _, cx| this.clear_query(cx))),
                )
            })
            .into_any_element()
    }

    fn topbar_actions(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = vec![];
        match self.page {
            Page::Containers => {
                if self.focus.is_none() {
                    out.push(
                        btn_primary("tb-run", Some("rocket"), t("运行容器"))
                            .on_click(cx.listener(|this, _, _, cx| this.open_run_modal(None, cx)))
                            .into_any_element(),
                    );
                }
            }
            Page::Images => {
                out.push(
                    btn_primary("tb-pull", Some("download"), t("拉取镜像"))
                        .on_click(cx.listener(|this, _, _, cx| this.open_pull_modal(None, cx)))
                        .into_any_element(),
                );
                let label = if self.updates_scanning {
                    t("检查中…")
                } else {
                    t("检查更新")
                };
                out.push(
                    btn_secondary("tb-scan-updates", Some("refresh-cw"), label)
                        .on_click(cx.listener(|this, _, _, cx| this.scan_updates(cx)))
                        .into_any_element(),
                );
            }
            Page::Stacks => {
                out.push(
                    btn_primary("tb-stack-deploy", Some("plus"), t("部署应用栈"))
                        .on_click(cx.listener(|this, _, _, cx| this.open_new_stack_modal(cx)))
                        .into_any_element(),
                );
                out.push(
                    btn_secondary("tb-templates", Some("package"), t("应用模板"))
                        .on_click(cx.listener(|this, _, _, cx| this.open_templates_modal(cx)))
                        .into_any_element(),
                );
            }
            Page::Volumes => {
                out.push(
                    btn_primary("tb-new-volume", Some("plus"), t("新建数据卷"))
                        .on_click(cx.listener(|this, _, _, cx| this.open_create_volume_modal(cx)))
                        .into_any_element(),
                );
            }
            Page::Networks => {
                out.push(
                    btn_primary("tb-new-network", Some("plus"), t("新建网络"))
                        .on_click(cx.listener(|this, _, _, cx| this.open_create_network_modal(cx)))
                        .into_any_element(),
                );
            }
            Page::Pods => {
                if self
                    .config
                    .active()
                    .map(|p| p.kind.supports_pods())
                    .unwrap_or(false)
                {
                    out.push(
                        btn_primary("tb-new-pod", Some("plus"), t("创建 Pod"))
                            .on_click(cx.listener(|this, _, _, cx| this.open_create_pod_modal(cx)))
                            .into_any_element(),
                    );
                }
            }
            Page::Security => {
                let label = if self.audit_loading {
                    t("巡检中…")
                } else {
                    t("重新巡检")
                };
                out.push(
                    btn_secondary("tb-audit", Some("shield-check"), label)
                        .on_click(cx.listener(|this, _, _, cx| this.run_audit(cx)))
                        .into_any_element(),
                );
            }
            Page::Updates => {
                let available = self
                    .snapshot
                    .images
                    .iter()
                    .filter(|img| {
                        self.updates
                            .get(&img.update_key())
                            .map(|r| {
                                r.status == crate::backend::registry::UpdateStatus::UpdateAvailable
                            })
                            .unwrap_or(false)
                    })
                    .count();
                let label = if self.updates_scanning {
                    t("检查中…")
                } else {
                    t("检查更新")
                };
                let btn = if available > 0 {
                    btn_primary("tb-scan-updates", Some("refresh-cw"), label)
                } else {
                    btn_secondary("tb-scan-updates", Some("refresh-cw"), label)
                };
                out.push(
                    btn.on_click(cx.listener(|this, _, _, cx| this.scan_updates(cx)))
                        .into_any_element(),
                );
                if available > 0 {
                    out.push(
                        btn_secondary(
                            "tb-pull-all-updates",
                            Some("download"),
                            tf!("拉取全部 ({})", available),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.ask_pull_all_updates(cx)))
                        .into_any_element(),
                    );
                }
            }
            _ => {}
        }
        out
    }

    pub(crate) fn render_topbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let page = self.page;
        let (title, subtitle) = if page == Page::Containers && self.focus.is_some() {
            let name = self
                .focus
                .as_ref()
                .and_then(|f| f.detail.as_ref().map(|d| d.name.clone()))
                .or_else(|| self.focus.as_ref().map(|f| short_id(&f.id)))
                .unwrap_or_default();
            (
                t("容器详情").to_string(),
                tf!("{} · 实时状态、日志与容器内终端", name),
            )
        } else {
            (page.title().to_string(), page.subtitle().to_string())
        };

        let actions = self.topbar_actions(cx);
        let has_actions = !actions.is_empty();
        let kbd_label = if cfg!(target_os = "macos") {
            "⌘ K"
        } else {
            "Ctrl K"
        };
        let refreshing = self.refreshing;

        let mut right = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .flex_none()
            .children(actions);
        if has_actions {
            right = right.child(div().w(px(1.)).h(px(22.)).bg(theme::border()).mx(px(2.)));
        }
        right = right.child(
            div()
                .id("topbar-search")
                .flex()
                .items_center()
                .gap(px(8.))
                .h(px(34.))
                .w(px(212.))
                .px(px(10.))
                .rounded(px(9.))
                .bg(theme::surface())
                .border_1()
                .border_color(theme::border())
                .cursor_pointer()
                .hover(|s| s.bg(theme::surface2()).border_color(theme::border_hi()))
                .on_click(cx.listener(|this, _, _, cx| this.open_palette(cx)))
                .child(icon("search").size(px(15.)).text_color(theme::faint()))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.))
                        .text_color(theme::faint())
                        .child(t("搜索或跳转…")),
                )
                .child(kbd(kbd_label)),
        );
        if self.pending_tasks > 0 {
            right = right.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme::accent())
                    .child(icon("loader-circle").size(px(15.)))
                    .child(tf!("{} 项任务中", self.pending_tasks)),
            );
        }
        let refresh_color = if refreshing {
            theme::accent()
        } else {
            theme::muted()
        };
        right = right
            .child(
                icon_btn("topbar-refresh", "rotate-cw", refresh_color, theme::text())
                    .on_click(cx.listener(|this, _, _, cx| this.refresh_now(cx))),
            )
            .child(
                div()
                    .relative()
                    .child(
                        icon_btn("topbar-activity", "history", theme::muted(), theme::text())
                            .on_click(cx.listener(|this, _, _, cx| this.open_activity_drawer(cx))),
                    )
                    .when(!self.activity.is_empty(), |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(3.))
                                .right(px(3.))
                                .size(px(6.))
                                .rounded_full()
                                .bg(theme::accent()),
                        )
                    }),
            );

        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_none()
            .h(px(68.))
            .px(px(26.))
            .gap(px(16.))
            .border_b_1()
            .border_color(theme::border().opacity(0.75))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .min_w(px(0.))
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .truncate()
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::muted())
                            .truncate()
                            .child(subtitle),
                    ),
            )
            .child(right)
            .into_any_element()
    }

    pub(crate) fn render_loading(&self, _cx: &mut Context<Self>) -> AnyElement {
        let name = self
            .config
            .active()
            .map(|p| p.name.clone())
            .unwrap_or_else(|| t("引擎").into());
        let kind = self
            .config
            .active()
            .map(|p| p.kind)
            .unwrap_or(EngineKind::Docker);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(14.))
            .p(px(28.))
            .child(brand_mark(56.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::text())
                    .child(
                        icon("loader-circle")
                            .size(px(18.))
                            .text_color(theme::accent()),
                    )
                    .child(tf!("正在连接 {}…", name)),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme::muted())
                    .child(tf!(
                        "通过 {} CLI 读取容器、镜像、数据卷与实时资源统计",
                        kind.display()
                    )),
            )
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .mt(px(12.))
                    .children((0..4).map(|i| {
                        let w = [150.0, 150.0, 150.0, 150.0][i];
                        div()
                            .w(px(w))
                            .h(px(76.))
                            .rounded(px(12.))
                            .bg(theme::surface())
                            .border_1()
                            .border_color(theme::border())
                            .p(px(14.))
                            .flex()
                            .flex_col()
                            .gap(px(10.))
                            .child(
                                div()
                                    .w(px(46.))
                                    .h(px(8.))
                                    .rounded(px(4.))
                                    .bg(theme::surface2()),
                            )
                            .child(
                                div()
                                    .w(px(72.))
                                    .h(px(18.))
                                    .rounded(px(6.))
                                    .bg(theme::surface2()),
                            )
                    })),
            )
            .into_any_element()
    }

    pub(crate) fn render_offline(&self, cx: &mut Context<Self>) -> AnyElement {
        let profile = self.config.active().cloned();
        let name = profile
            .as_ref()
            .map(|p| p.name.clone())
            .unwrap_or_else(|| t("引擎").into());
        let kind = profile
            .as_ref()
            .map(|p| p.kind)
            .unwrap_or(EngineKind::Docker);
        let error = self
            .snapshot
            .info
            .error
            .clone()
            .filter(|e| !e.trim().is_empty())
            .unwrap_or_else(|| t("引擎没有返回错误详情").into());
        let next_id = self.next_profile_id();
        let hint = match kind {
            EngineKind::Docker => t(
                "确认 Docker 已启动（Docker Desktop，或 systemctl start docker），并检查当前用户是否有权限访问 /var/run/docker.sock。",
            ),
            EngineKind::Podman => t(
                "确认 Podman 可用（Linux 无需守护进程；macOS / Windows 请先运行 podman machine start），然后重试。",
            ),
        };

        let mut buttons = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .mt(px(4.))
            .child(
                btn_primary("offline-retry", Some("rotate-cw"), t("重试连接"))
                    .on_click(cx.listener(|this, _, _, cx| this.refresh_now(cx))),
            )
            .child(
                btn_secondary("offline-settings", Some("settings"), t("打开连接设置"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
            );
        if let Some(next) = next_id {
            buttons = buttons.child(
                btn_ghost("offline-switch", Some("zap"), t("切换到其他引擎")).on_click(
                    cx.listener(move |this, _, _, cx| this.switch_profile(next.clone(), cx)),
                ),
            );
        }

        div()
            .id("offline-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .size_full()
            .items_center()
            .justify_center()
            .p(px(28.))
            .overflow_y_scroll()
            .child(
                card_pad()
                    .w(px(660.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(13.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(46.))
                                    .rounded(px(13.))
                                    .bg(theme::red_soft())
                                    .text_color(theme::red())
                                    .child(icon("triangle-alert").size(px(23.))),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.))
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::text())
                                            .child(tf!("无法连接到 {}", name)),
                                    )
                                    .child(
                                        div().text_size(px(12.)).text_color(theme::muted()).child(
                                            tf!(
                                                "{} 引擎当前不可用，数据面板已暂停刷新",
                                                kind.display()
                                            ),
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .p(px(13.))
                            .rounded(px(10.))
                            .bg(theme::code_bg())
                            .border_1()
                            .border_color(theme::border())
                            .font_family(theme::FONT_MONO)
                            .text_size(px(11.5))
                            .text_color(theme::error_text())
                            .child(error),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme::muted())
                            .line_height(px(20.))
                            .child(hint),
                    )
                    .child(buttons),
            )
            .into_any_element()
    }

    pub(crate) fn render_toasts(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.toasts.is_empty() {
            return div().into_any_element();
        }
        let mut col = div()
            .absolute()
            .top(px(78.))
            .right(px(22.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .w(px(360.));
        for t in &self.toasts {
            let color = t.kind.color();
            let id = t.id;
            col = col.child(
                div()
                    .id(format!("toast-{id}"))
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .p(px(12.))
                    .rounded(px(12.))
                    .bg(theme::surface2())
                    .border_1()
                    .border_color(color.opacity(0.38))
                    .shadow_lg()
                    .child(
                        icon(t.kind.icon())
                            .size(px(18.))
                            .text_color(color)
                            .mt(px(1.)),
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
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(t.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(theme::muted())
                                    .child(t.message.clone()),
                            ),
                    )
                    .child(
                        icon_btn(format!("toast-x-{id}"), "x", theme::faint(), theme::text())
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.dismiss_toast(id, cx)),
                            ),
                    ),
            );
        }
        col.into_any_element()
    }
}
