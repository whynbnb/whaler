pub(crate) mod chrome;
pub(crate) mod cleanup;
pub(crate) mod container_detail;
pub(crate) mod containers;
pub(crate) mod dashboard;
pub(crate) mod events;
pub(crate) mod images;
pub(crate) mod networks;
pub(crate) mod overlays;
pub(crate) mod pods;
pub(crate) mod security;
pub(crate) mod settings;
pub(crate) mod stacks;
pub(crate) mod updates;
pub(crate) mod volumes;

use crate::app::{Page, Whaler};
use gpui::{AnyElement, Context};

impl Whaler {
    pub(crate) fn render_page(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.page == Page::Settings {
            return self.render_settings(cx);
        }
        if !self.initial_loaded {
            return self.render_loading(cx);
        }
        if !self.snapshot.info.connected {
            return self.render_offline(cx);
        }
        match self.page {
            Page::Dashboard => self.render_dashboard(cx),
            Page::Containers => {
                if self.focus.is_some() {
                    self.render_container_detail(cx)
                } else {
                    self.render_containers(cx)
                }
            }
            Page::Images => self.render_images(cx),
            Page::Volumes => self.render_volumes(cx),
            Page::Networks => self.render_networks(cx),
            Page::Stacks => self.render_stacks(cx),
            Page::Pods => self.render_pods(cx),
            Page::Cleanup => self.render_cleanup(cx),
            Page::Security => self.render_security(cx),
            Page::Updates => self.render_updates(cx),
            Page::Events => self.render_events(cx),
            Page::Settings => self.render_settings(cx),
        }
    }
}
