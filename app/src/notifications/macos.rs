use super::Command;
use crate::net::Update;
use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSImage, NSRequestUserAttentionType, NSView, NSWindow};
use objc2_foundation::{NSData, NSString};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tokio::sync::mpsc::{Receiver, UnboundedSender};

#[path = "macos_icon.rs"]
mod icon;

pub(crate) fn native_window(window: &gpui::Window) -> Option<Retained<NSWindow>> {
    MainThreadMarker::new()?;
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return None;
    };
    // The borrowed window handle keeps its AppKit view alive through this call on the main thread.
    let view = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
    view.window()
}

pub(crate) fn restore(window: &NSWindow) {
    NSApplication::sharedApplication(window.mtm()).activate();
    if window.isMiniaturized() {
        window.deminiaturize(None);
    }
    if !window.isVisible()
        && let Some(view) = window.contentView()
    {
        view.setNeedsDisplay(true);
    }
    window.makeKeyAndOrderFront(None);
}

pub(super) fn clear_badge() {
    if let Some(mtm) = MainThreadMarker::new() {
        NSApplication::sharedApplication(mtm)
            .dockTile()
            .setBadgeLabel(None);
    }
}

pub(super) fn refresh_icon() {
    use crate::branding::IconSet;

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let bytes: &[u8] = match crate::branding::selected() {
        IconSet::Gravecord => {
            include_bytes!("../../assets/branding/gravecord/app/gravecord_256.png")
        }
        IconSet::Original => include_bytes!("../../assets/branding/original/app/app.ico"),
    };
    let Ok(bytes) = icon::padded_png(bytes) else {
        return;
    };
    if let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&bytes)) {
        let app = NSApplication::sharedApplication(mtm);
        // SAFETY: The owned image is retained throughout the AppKit call on the main thread.
        unsafe { app.setApplicationIconImage(Some(&image)) };
    }
}

pub(super) fn start(
    cx: &gpui::App,
    mut commands: Receiver<Command>,
    updates: UnboundedSender<Update>,
) -> gpui::Task<()> {
    cx.spawn(async move |cx| {
        // A session's notification can only activate a channel in that same session.
        let prefix = format!("gravecord-{}/", uuid::Uuid::new_v4());
        let click_prefix = prefix.clone();
        cx.update(|cx| {
            cx.on_system_notification_response(move |response, _| {
                if let Some(channel) = response
                    .tag
                    .strip_prefix(&click_prefix)
                    .and_then(|id| id.parse().ok())
                {
                    let _ = updates.send(Update::NotificationClicked(channel));
                }
            });
        });
        let mtm = MainThreadMarker::new()
            .expect("GPUI's foreground notifications task runs on the main thread");
        let app = NSApplication::sharedApplication(mtm);
        let dock = app.dockTile();
        let mut attention = None;
        while let Some(command) = commands.recv().await {
            match command {
                Command::Show(notice, _) => {
                    cx.update(|cx| {
                        cx.show_system_notification(gpui::SystemNotification {
                            tag: format!("{prefix}{}", notice.channel).into(),
                            title: notice.title.into(),
                            body: notice.body.into(),
                            actions: Vec::new(),
                        });
                    });
                }
                Command::Clear(channel) => {
                    cx.update(|cx| cx.dismiss_system_notification(&format!("{prefix}{channel}")));
                }
                Command::Badge(count, _) => {
                    let label = match count {
                        0 => None,
                        ..0 => Some(NSString::from_str("•")),
                        _ => Some(NSString::from_str(&count.to_string())),
                    };
                    dock.setBadgeLabel(label.as_deref());
                }
                Command::Flash(true) if attention.is_none() => {
                    attention = Some(
                        app.requestUserAttention(NSRequestUserAttentionType::InformationalRequest),
                    );
                }
                Command::Flash(false) => {
                    if let Some(request) = attention.take() {
                        app.cancelUserAttentionRequest(request);
                    }
                }
                Command::Window(_) | Command::TaskbarReady | Command::Flash(true) => {}
            }
        }
    })
}
