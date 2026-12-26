use eframe::egui;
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

#[derive(Default)]
struct BenchApp {
    count: usize,
}

impl eframe::App for BenchApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // First UI pass: closest equivalent to GPUI's first render().
        signal_ready();

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Rust GUI Bench");
            ui.add_space(8.0);
            ui.label(format!("Clicked {} times", self.count));
            ui.add_space(8.0);
            if ui
                .add_sized([160.0, 32.0], egui::Button::new("Click me"))
                .clicked()
            {
                self.count += 1;
            }
            ui.add_space(8.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for i in 1..=100 {
                        ui.label(format!("Row {i:03} - same sample data"));
                        ui.separator();
                    }
                });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Bench egui"),
        ..Default::default()
    };
    eframe::run_native(
        "Bench egui",
        options,
        Box::new(|_cc| Ok(Box::<BenchApp>::default())),
    )
}
