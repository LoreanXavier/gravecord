use crate::{KEYBOARD_KEY, KEYBOARD_MODIFIER_KEY, MOUSE_BUTTON, Part};
use std::sync::{Once, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const SESSION: i32 = 0;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
}

/// The app persists Windows virtual keys. Map those values to the corresponding macOS ANSI positions.
fn key_codes(vk: u32) -> &'static [u16] {
    match vk {
        8 => &[51],
        9 => &[48],
        13 => &[36, 76],
        16 | 160 | 161 => &[56, 60],
        17 | 162 | 163 => &[59, 62],
        18 | 164 | 165 => &[58, 61],
        20 => &[57],
        27 => &[53],
        32 => &[49],
        33 => &[116],
        34 => &[121],
        35 => &[119],
        36 => &[115],
        37 => &[123],
        38 => &[126],
        39 => &[124],
        40 => &[125],
        45 => &[114],
        46 => &[117],
        48..=57 => &[29, 18, 19, 20, 21, 23, 22, 26, 28, 25][(vk - 48) as usize..][..1],
        65..=90 => &[
            0, 11, 8, 2, 14, 3, 5, 4, 34, 38, 40, 37, 46, 45, 31, 35, 12, 15, 1, 17, 32, 9, 13, 7,
            16, 6,
        ][(vk - 65) as usize..][..1],
        91..=93 => &[55, 54],
        96..=105 => &[82, 83, 84, 85, 86, 87, 88, 89, 91, 92][(vk - 96) as usize..][..1],
        106 => &[67],
        107 => &[69],
        109 => &[78],
        110 => &[65],
        111 => &[75],
        112..=131 => &[
            122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80,
            90,
        ][(vk - 112) as usize..][..1],
        144 => &[71],
        186 => &[41],
        187 => &[24],
        188 => &[43],
        189 => &[27],
        190 => &[47],
        191 => &[44],
        192 | 223 => &[50],
        219 => &[33],
        220 => &[42],
        221 => &[30],
        222 => &[39],
        226 => &[81],
        _ => &[],
    }
}

fn down([kind, code, _]: Part) -> bool {
    // These native calls query only the keys and buttons in the user's shortcut.
    unsafe {
        match kind {
            KEYBOARD_KEY | KEYBOARD_MODIFIER_KEY => key_codes(code)
                .iter()
                .any(|&key| CGEventSourceKeyState(SESSION, key)),
            MOUSE_BUTTON if (1..=31).contains(&code) => CGEventSourceButtonState(SESSION, code),
            _ => false,
        }
    }
}

pub struct Hook {
    updates: Option<mpsc::Sender<Vec<Part>>>,
    worker: Option<JoinHandle<()>>,
}

pub fn start(
    mut shortcut: Vec<Part>,
    on_change: impl Fn(bool) + Send + Sync + 'static,
) -> Result<Hook, &'static str> {
    static REQUEST_PERMISSION: Once = Once::new();
    if !unsafe { CGPreflightListenEventAccess() } {
        REQUEST_PERMISSION.call_once(|| unsafe {
            CGRequestListenEventAccess();
        });
        return Err("Allow gravecord in System Settings → Privacy & Security → Input Monitoring");
    }

    let (updates, changes) = mpsc::channel();
    let worker = thread::Builder::new()
        .name("gravecord-hotkey".to_owned())
        .spawn(move || {
            let mut held = false;
            loop {
                let next = !shortcut.is_empty() && shortcut.iter().copied().all(down);
                if std::mem::replace(&mut held, next) != next {
                    on_change(next);
                }
                match changes.recv_timeout(Duration::from_millis(12)) {
                    Ok(updated) => shortcut = updated,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            if held {
                on_change(false);
            }
        })
        .map_err(|_| "Could not start the macOS keybind worker")?;
    Ok(Hook {
        updates: Some(updates),
        worker: Some(worker),
    })
}

impl Hook {
    pub fn set_shortcut(&self, shortcut: Vec<Part>) {
        if let Some(updates) = &self.updates {
            let _ = updates.send(shortcut);
        }
    }

    pub fn stop(self) {}
}

impl Drop for Hook {
    fn drop(&mut self) {
        self.updates.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
