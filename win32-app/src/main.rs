//! Win32 API 直接版。Microsoft公式 windows クレートで、
//! 他アプリと同じ画面（見出し・カウンター・100行リスト）を作る。
#![windows_subsystem = "windows"]

use std::sync::atomic::{AtomicU32, Ordering};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, HBRUSH, UpdateWindow};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

const ID_BUTTON: i32 = 1001;
static COUNT: AtomicU32 = AtomicU32::new(0);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn create_child(
    class: PCWSTR,
    text: PCWSTR,
    style: WINDOW_STYLE,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    parent: HWND,
    id: i32,
    instance: HINSTANCE,
) -> HWND {
    CreateWindowExW(
        WINDOW_EX_STYLE(0),
        class,
        text,
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        width,
        height,
        Some(parent),
        Some(HMENU(id as isize as *mut core::ffi::c_void)),
        Some(instance),
        None,
    )
    .unwrap_or_default()
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND if (wparam.0 & 0xffff) as i32 == ID_BUTTON => {
                let count = COUNT.fetch_add(1, Ordering::Relaxed) + 1;
                if let Ok(button) = GetDlgItem(Some(hwnd), ID_BUTTON) {
                    let text = wide(&format!("Count: {count}"));
                    let _ = SetWindowTextW(button, PCWSTR(text.as_ptr()));
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn main() {
    unsafe {
        let module = GetModuleHandleW(None).expect("GetModuleHandleW");
        let instance = HINSTANCE(module.0);
        let class_name = w!("BenchWin32Window");

        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            lpszClassName: class_name,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize as *mut core::ffi::c_void),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("Win32 bench"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            600,
            None,
            None,
            Some(instance),
            None,
        )
        .expect("CreateWindowExW");

        create_child(
            w!("STATIC"),
            w!("Win32 bench"),
            WINDOW_STYLE(0),
            16,
            16,
            400,
            40,
            hwnd,
            1000,
            instance,
        );
        create_child(
            w!("BUTTON"),
            w!("Count: 0"),
            WINDOW_STYLE(BS_PUSHBUTTON as u32),
            16,
            64,
            200,
            36,
            hwnd,
            ID_BUTTON,
            instance,
        );
        let list = create_child(
            w!("LISTBOX"),
            w!(""),
            WINDOW_STYLE(LBS_NOTIFY as u32 | WS_VSCROLL.0),
            16,
            116,
            760,
            420,
            hwnd,
            1002,
            instance,
        );
        for i in 0..100 {
            let row = wide(&format!("Row {i}"));
            SendMessageW(
                list,
                LB_ADDSTRING,
                Some(WPARAM(0)),
                Some(LPARAM(row.as_ptr() as isize)),
            );
        }

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);

        if let Ok(path) = std::env::var("BENCH_READY_FILE") {
            let _ = std::fs::write(path, "ready");
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
