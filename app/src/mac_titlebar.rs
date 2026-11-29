use crate::notifications::macos::native_window;
use gpui::{WindowId, div, prelude::*};
use objc2::rc::Weak;
use objc2_app_kit::NSWindowStyleMask;
use objc2_foundation::NSRect;
use std::cell::Cell;

struct FilledFrame {
    window_id: WindowId,
    filled: NSRect,
    previous: NSRect,
}

thread_local! {
    // The login screen and signed-in header share the same native window.
    static FILLED: Cell<Option<FilledFrame>> = const { Cell::new(None) };
}

pub fn fill_target() -> impl IntoElement {
    div()
        .id("mac-titlebar-fill")
        .absolute()
        .inset_0()
        .on_click(|event, window, cx| {
            if event.click_count() != 2 || !window.is_resizable() || window.is_simple_fullscreen() {
                return;
            }
            let Some(native) = native_window(window) else {
                return;
            };
            let native = Weak::from_retained(&native);
            let window_id = window.window_handle().window_id();

            // AppKit can call GPUI's resize handler synchronously. Let input dispatch finish first.
            cx.foreground_executor()
                .spawn(async move {
                    let Some(native) = native.load() else {
                        return;
                    };
                    if native.styleMask().contains(NSWindowStyleMask::FullScreen) {
                        return;
                    }
                    let Some(screen) = native.screen() else {
                        return;
                    };
                    let available = screen.visibleFrame();
                    let frame = native.frame();
                    let saved = FILLED.take();
                    if let Some(saved) =
                        saved.filter(|saved| saved.window_id == window_id && saved.filled == frame)
                    {
                        native.setFrame_display(saved.previous, true);
                    } else if frame != available {
                        native.setFrame_display(available, true);
                        FILLED.set(Some(FilledFrame {
                            window_id,
                            filled: native.frame(),
                            previous: frame,
                        }));
                    }
                })
                .detach();
        })
}
