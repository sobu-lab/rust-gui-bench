use iced::widget::{button, column, scrollable, text};
use iced::{Element, Size};

#[derive(Default)]
struct App {
    count: u32,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.count += 1,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            if let Ok(path) = std::env::var("BENCH_READY_FILE") {
                let _ = std::fs::write(path, "ready");
            }
        });
        let rows = (0..100).fold(column![], |col, i| col.push(text(format!("Row {i}"))));
        column![
            text("Iced bench").size(32),
            button(text(format!("Count: {}", self.count))).on_press(Message::Increment),
            scrollable(rows).height(400),
        ]
        .spacing(12)
        .padding(16)
        .into()
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("Iced bench")
        .window_size(Size::new(800.0, 600.0))
        .run()
}
