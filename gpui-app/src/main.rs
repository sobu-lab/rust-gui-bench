use gpui::{
    div, prelude::*, px, rgb, size, App, Bounds, Context, TitlebarOptions, Window, WindowBounds,
    WindowOptions,
};
use gpui_platform::application;
use std::fs;
use std::sync::Once;

static READY_ONCE: Once = Once::new();

fn signal_ready() {
    READY_ONCE.call_once(|| {
        if let Ok(path) = std::env::var("BENCH_READY_FILE") {
            let _ = fs::write(path, b"ready\n");
        }
    });
}

struct BenchApp {
    count: usize,
}

impl Render for BenchApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        signal_ready();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x111827))
            .p_6()
            .gap_4()
            .child(div().text_2xl().child("GPUI vs Tauri"))
            .child(format!("Clicked {} times", self.count))
            .child(
                div()
                    .id("increment")
                    .w(px(160.))
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(0x2563eb))
                    .text_color(rgb(0xffffff))
                    .cursor_pointer()
                    .child("Click me")
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("rows")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .overflow_y_scroll()
                    .children((1..=100).map(|i| {
                        div()
                            .py_1()
                            .border_b_1()
                            .border_color(rgb(0xe5e7eb))
                            .child(format!("Row {i:03} - same sample data"))
                    })),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(800.), px(600.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Bench GPUI".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_window, cx| cx.new(|_| BenchApp { count: 0 }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
