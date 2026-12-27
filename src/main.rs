use gpui::{
    App, AppContext, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, prelude::*,
    px, size,
};
use gpui_platform::application;
use whaler::app::{CloseOverlay, OpenPalette, RefreshEngine, Whaler};
use whaler::assets::{self, Assets};
use whaler::input::{
    Backspace, Cancel, Copy, Cut, Delete, Down, End, Home, Left, Paste, Right, SelectAll,
    SelectLeft, SelectRight, ShowCharacterPalette, Submit, Up,
};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    application().with_assets(Assets).run(|cx: &mut App| {
        assets::load_fonts(cx);

        let input = Some("WhalerInput");
        cx.bind_keys([
            KeyBinding::new("backspace", Backspace, input),
            KeyBinding::new("delete", Delete, input),
            KeyBinding::new("left", Left, input),
            KeyBinding::new("right", Right, input),
            KeyBinding::new("shift-left", SelectLeft, input),
            KeyBinding::new("shift-right", SelectRight, input),
            KeyBinding::new("cmd-a", SelectAll, input),
            KeyBinding::new("ctrl-a", SelectAll, input),
            KeyBinding::new("cmd-v", Paste, input),
            KeyBinding::new("ctrl-v", Paste, input),
            KeyBinding::new("cmd-c", Copy, input),
            KeyBinding::new("ctrl-c", Copy, input),
            KeyBinding::new("cmd-x", Cut, input),
            KeyBinding::new("ctrl-x", Cut, input),
            KeyBinding::new("home", Home, input),
            KeyBinding::new("end", End, input),
            KeyBinding::new("enter", Submit, input),
            KeyBinding::new("escape", Cancel, input),
            KeyBinding::new("up", Up, input),
            KeyBinding::new("down", Down, input),
            KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, input),
            // Global shortcuts
            KeyBinding::new("cmd-k", OpenPalette, None),
            KeyBinding::new("ctrl-k", OpenPalette, None),
            KeyBinding::new("cmd-r", RefreshEngine, None),
            KeyBinding::new("ctrl-r", RefreshEngine, None),
            KeyBinding::new("escape", CloseOverlay, Some("WhalerRoot")),
        ]);

        cx.set_app_identity(whaler::APP_ID, whaler::APP_NAME);

        let bounds = Bounds::centered(None, size(px(1520.), px(960.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Whaler".into()),
                ..Default::default()
            }),
            app_id: Some(whaler::APP_ID.into()),
            icon: assets::window_icon(),
            window_min_size: Some(size(px(1320.), px(800.))),
            ..Default::default()
        };
        cx.open_window(options, |_window, cx| {
            let whaler = cx.new(Whaler::new);
            whaler.update(cx, |whaler, cx| whaler.boot(cx));
            whaler
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
