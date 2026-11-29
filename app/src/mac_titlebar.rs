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
    static RESIZING: Cell<bool> = const { Cell::new(false) };
}

pub fn fill_target() -> impl IntoElement {
    div()
        .id("mac-titlebar-fill")
        .absolute()
        .inset_0()
        .on_click(|event, window, cx| {
            if event.click_count() != 2
                || !window.is_resizable()
                || window.is_simple_fullscreen()
                || RESIZING.get()
            {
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
                    let animate = !crate::ui::motion::system_prefers_reduced_motion();
                    if let Some(saved) =
                        saved.filter(|saved| saved.window_id == window_id && saved.filled == frame)
                    {
                        RESIZING.set(true);
                        native.setFrame_display_animate(saved.previous, true, animate);
                        RESIZING.set(false);
                    } else if frame != available {
                        RESIZING.set(true);
                        native.setFrame_display_animate(available, true, animate);
                        FILLED.set(Some(FilledFrame {
                            window_id,
                            filled: native.frame(),
                            previous: frame,
                        }));
                        RESIZING.set(false);
                    }
                })
                .detach();
        })
}
