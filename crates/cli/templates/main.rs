use std::borrow::Cow;

use gpui::{
    AppContext as _, Styled as _, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions, px,
    size,
};
use gpui_deck::Root;
use ui::preset;

pub mod gallery;
#[allow(dead_code, unused_imports)] // The installed sources expose more controls than this gallery uses.
mod ui;

fn main() {
    gpui_platform::application().run(|cx| {
        cx.text_system()
            .add_fonts(vec![
                Cow::Borrowed(include_bytes!("ui/preset/assets/Pretendard-Regular.otf")),
                Cow::Borrowed(include_bytes!("ui/preset/assets/Pretendard-Medium.otf")),
                Cow::Borrowed(include_bytes!("ui/preset/assets/Pretendard-SemiBold.otf")),
            ])
            .expect("register the gallery's Pretendard fonts");
        gpui_deck::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(env!("CARGO_PKG_NAME").into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::centered(None, size(px(1176.), px(806.)), cx)),
                ..WindowOptions::default()
            },
            |window, cx| {
                let gallery = gallery::open(CREATE_DARK_MODE, window, cx);
                cx.new(|cx| Root::new(gallery, window, cx).font_family("Pretendard"))
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
