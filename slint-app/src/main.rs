use slint::{ModelRc, RenderingState, SharedString, VecModel};
use std::fs;
use std::rc::Rc;
use std::sync::Once;

static READY_ONCE: Once = Once::new();

fn signal_ready() {
    READY_ONCE.call_once(|| {
        if let Ok(path) = std::env::var("BENCH_READY_FILE") {
            let _ = fs::write(path, b"ready\n");
        }
    });
}

slint::slint! {
    #[edition = "1.19"]
    import { Button, VerticalBox, ListView } from "std-widgets.slint";

    export component AppWindow inherits Window {
        title: "Bench Slint";
        width: 800px;
        height: 600px;

        in property <[string]> rows;
        property <int> count: 0;

        VerticalBox {
            padding: 24px;
            spacing: 16px;

            Text {
                text: "Rust GUI Bench";
                font-size: 24px;
            }
            Text {
                text: "Clicked " + root.count + " times";
            }
            Button {
                text: "Click me";
                width: 160px;
                clicked => { root.count += 1; }
            }
            ListView {
                vertical-stretch: 1;
                for row in root.rows: Text {
                    text: row;
                    height: 24px;
                }
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;

    let rows: Vec<SharedString> = (1..=100)
        .map(|i| format!("Row {i:03} - same sample data").into())
        .collect();
    app.set_rows(ModelRc::from(Rc::new(VecModel::from(rows))));

    // After the first frame is rendered: closest to the other apps' ready point.
    // The software renderer (used when OpenGL is unavailable, e.g. on a
    // Windows Server VM) does not support rendering notifiers, so fall back
    // to a zero-delay timer that fires once the event loop starts.
    let notifier = app.window().set_rendering_notifier(|state, _graphics_api| {
        if matches!(state, RenderingState::AfterRendering) {
            signal_ready();
        }
    });
    if notifier.is_err() {
        slint::Timer::single_shot(std::time::Duration::ZERO, signal_ready);
    }

    app.run()
}
