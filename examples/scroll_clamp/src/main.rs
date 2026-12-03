// A window, not a console: the example is launched by double-clicking the
// binary as often as from a shell, and Windows would otherwise put a console
// beside the window.
#![windows_subsystem = "windows"]

// The same repro as the C++ port's `examples/scroll_clamp.cpp`: an
// `overflow_y_scroll` box whose content is taller than the window at first and
// shorter after the window is made taller.
//
// Reproduce: make the window short (about 400 DIP tall), scroll the list to the
// bottom, then make it taller (about 800). gpui clamps the tracked
// `ScrollHandle` in `clamp_scroll_position` while laying the box out, so the
// list comes back to its top and the header's offset reads 0.

use gpui_kit::*;

struct ScrollClamp {
    handle: ScrollHandle,
    // The window size the last frame drew, to notice a resize.
    size: Size<Pixels>,
}

impl Render for ScrollClamp {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // `overflow_y_scroll` clamps the handle while the box is laid out, after
        // this render read it, so a resize asks for one more frame: the header
        // then prints the clamped offset instead of the pre-resize one.
        let size = window.bounds().size;
        if size != self.size {
            self.size = size;
            window.request_animation_frame();
        }
        // 0.0 - x, not -x: a zero offset would print "-0".
        let scrolled = 0.0 - f32::from(self.handle.offset().y);
        let row = |index: usize| {
            div()
                .h(px(100.))
                .w_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .border_b_1()
                .border_color(rgb(0xe4e4e7))
                .child(format!("Row {index}"))
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x18181b))
            .child(
                div()
                    .h(px(48.))
                    .w_full()
                    .flex_shrink_0()
                    .px_4()
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(rgb(0xe4e4e7))
                    .child(format!(
                        "scrollY: {scrolled:.0}  (scroll to the bottom, then grow the window)"
                    )),
            )
            .child(
                div()
                    .id("list")
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.handle)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .w_full()
                            .children((1..=6).map(row)),
                    ),
            )
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            app_id: Some("gpui-scroll-clamp".into()),
            window_bounds: Some(WindowBounds::centered(None, size(px(600.), px(400.)), cx)),
            titlebar: Some(TitlebarOptions {
                title: Some("Scroll clamp".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|_| ScrollClamp {
                handle: ScrollHandle::new(),
                size: Size::default(),
            })
        })
        .expect("open scroll clamp example");
    });
}
