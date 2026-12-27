//! winsafe 版。Win32の部品を安全に包んだクレートで、
//! 他アプリと同じ画面（見出し・カウンター・100行リスト）を作る。
#![windows_subsystem = "windows"]

use std::cell::Cell;
use std::rc::Rc;
use winsafe::{self as w, gui, prelude::*};

#[derive(Clone)]
struct MyWindow {
    wnd: gui::WindowMain,
    btn: gui::Button,
}

impl MyWindow {
    fn create_and_run() -> w::AnyResult<i32> {
        let wnd = gui::WindowMain::new(gui::WindowMainOpts {
            title: "Winsafe bench",
            size: gui::dpi(800, 600),
            ..Default::default()
        });

        let _label = gui::Label::new(
            &wnd,
            gui::LabelOpts {
                text: "Winsafe bench",
                position: gui::dpi(16, 16),
                size: gui::dpi(400, 40),
                ..Default::default()
            },
        );

        let btn = gui::Button::new(
            &wnd,
            gui::ButtonOpts {
                text: "Count: 0",
                position: gui::dpi(16, 64),
                width: 200,
                height: 36,
                ..Default::default()
            },
        );

        let list = gui::ListBox::new(
            &wnd,
            gui::ListBoxOpts {
                position: gui::dpi(16, 116),
                size: gui::dpi(760, 420),
                ..Default::default()
            },
        );
        let rows: Vec<String> = (0..100).map(|i| format!("Row {i}")).collect();
        let row_refs: Vec<&str> = rows.iter().map(|s| s.as_str()).collect();
        let _ = list.items().add(&row_refs);

        let new_self = Self { wnd, btn };
        new_self.events();
        new_self.wnd.run_main(None)
    }

    fn events(&self) {
        let btn = self.btn.clone();
        let count = Rc::new(Cell::new(0u32));
        self.btn.on().bn_clicked(move || {
            count.set(count.get() + 1);
            btn.hwnd().SetWindowText(&format!("Count: {}", count.get()))?;
            Ok(())
        });

        self.wnd.on().wm_show_window(|_| {
            if let Ok(path) = std::env::var("BENCH_READY_FILE") {
                let _ = std::fs::write(path, "ready");
            }
            Ok(())
        });
    }
}

fn main() {
    if let Err(e) = MyWindow::create_and_run() {
        eprintln!("{e}");
    }
}
