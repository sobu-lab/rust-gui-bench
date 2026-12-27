use dioxus::prelude::*;

fn main() {
    let config = dioxus::desktop::Config::new().with_window(
        dioxus::desktop::WindowBuilder::new()
            .with_title("Dioxus bench")
            .with_inner_size(dioxus::desktop::LogicalSize::new(800.0, 600.0)),
    );
    LaunchBuilder::desktop().with_cfg(config).launch(App);
}

#[component]
fn App() -> Element {
    let mut count = use_signal(|| 0);
    use_effect(|| {
        if let Ok(path) = std::env::var("BENCH_READY_FILE") {
            let _ = std::fs::write(path, "ready");
        }
    });
    rsx! {
        div {
            h1 { "Dioxus bench" }
            button { onclick: move |_| count += 1, "Count: {count}" }
            div { style: "height: 400px; overflow-y: scroll;",
                for i in 0..100 {
                    div { "Row {i}" }
                }
            }
        }
    }
}
