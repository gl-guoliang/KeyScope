//! Temporary protection for the focused KeyScope recorder. No hook runs in CLI/MCP mode.
//! Only the latest modified combination is passed to the page, never ordinary text.
use crate::key::Key;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    ptr::null_mut,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::HWND,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::KeyboardAndMouse::GetAsyncKeyState, WindowsAndMessaging::*},
};

const LEASE: Duration = Duration::from_millis(500);
const MODS: [(u32, u32); 8] = [
    (0xa2, 2),
    (0xa3, 2),
    (0xa0, 4),
    (0xa1, 4),
    (0xa4, 1),
    (0xa5, 1),
    (0x5b, 8),
    (0x5c, 8),
];
#[derive(Default)]
struct Chord {
    cancelled: bool,
    down: [bool; 8], // separate left and right keys
    inherited: [bool; 8],
    blocked: [u64; 4],
    latest: Option<Key>,
}
impl Chord {
    fn mask(&self) -> u32 {
        MODS.iter()
            .enumerate()
            .filter(|(i, _)| self.down[*i])
            .fold(0, |m, (_, (_, bit))| m | bit)
    }
    fn process(&mut self, v: u32, up: bool) -> bool {
        if self.cancelled {
            return false;
        }
        if v == 27 && !up {
            self.cancelled = true;
            self.latest = None;
            return false;
        }
        if let Some(i) = MODS.iter().position(|x| x.0 == v) {
            let swallow = !self.inherited[i] && (!up || self.down[i]);
            self.down[i] = !up;
            if up {
                self.inherited[i] = false
            }
            return swallow;
        }
        // Plain typing, Escape and Tab navigation without modifiers stay with the browser.
        if v >= 256 || v == 27 {
            return false;
        }
        let idx = (v / 64) as usize;
        let bit = 1u64 << (v % 64);
        let held = self.blocked[idx] & bit != 0;
        if up {
            self.blocked[idx] &= !bit;
            return held;
        }
        if held {
            return true;
        }
        let mask = self.mask();
        if mask == 0 {
            return false;
        }
        self.blocked[idx] |= bit;
        self.latest = Some(Key(mask, v));
        true
    }
}
struct Active {
    hwnd: HWND,
    marker: String,
    desktop: bool,
    refreshed: Instant,
    keys: Chord,
}
impl Active {
    fn visible(&self) -> bool {
        if self.hwnd.is_null() || self.refreshed.elapsed() >= LEASE {
            return false;
        }
        let mut name = [0u16; 256];
        // Only check the original foreground window. Never scan other windows.
        unsafe {
            if GetForegroundWindow() != self.hwnd {
                return false;
            }
            if self.desktop {
                return self.hwnd as usize == crate::desktop::handle();
            }
            let len = GetWindowTextW(self.hwnd, name.as_mut_ptr(), name.len() as i32);
            len > 0 && String::from_utf16_lossy(&name[..len as usize]).contains(&self.marker)
        }
    }
}
thread_local! {static CURRENT:RefCell<Option<Active>>=const{RefCell::new(None)};}
unsafe extern "system" fn filter(code: i32, w: usize, l: isize) -> isize {
    if code == 0
        && matches!(
            w as u32,
            WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP
        )
        && CURRENT.with(|cell| {
            let Ok(mut slot) = cell.try_borrow_mut() else {
                return false;
            };
            let Some(a) = slot.as_mut() else { return false };
            if !a.visible() {
                *slot = None;
                return false;
            }
            // WH_KEYBOARD_LL supplies KBDLLHOOKSTRUCT for HC_ACTION.
            let vk = unsafe { (*(l as *const KBDLLHOOKSTRUCT)).vkCode };
            a.keys
                .process(vk, matches!(w as u32, WM_KEYUP | WM_SYSKEYUP))
        })
    {
        return 1;
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}
type Poll = Sender<Value>;
fn run(token: String, rx: Receiver<Poll>) {
    let mut active = Active {
        hwnd: unsafe { GetForegroundWindow() },
        desktop: crate::desktop::handle() != 0,
        marker: format!("KeyScope · 快捷键检测 [{token}]"),
        refreshed: Instant::now(),
        keys: Chord::default(),
    };
    if !active.visible() {
        return;
    }
    for (i, (vk, _)) in MODS.iter().enumerate() {
        // If Ctrl was already down when focus arrived, let its release pass through.
        let held = unsafe { GetAsyncKeyState(*vk as i32) } < 0;
        active.keys.inherited[i] = held;
        active.keys.down[i] = held;
    }
    CURRENT.with(|s| s.replace(Some(active)));
    // Pump on a dedicated thread so scanning configurations or slow sockets cannot stall input.
    let hook = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(filter),
            GetModuleHandleW(std::ptr::null()),
            0,
        )
    };
    if hook.is_null() {
        return;
    }
    loop {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        unsafe {
            PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE);
        }
        let request = match rx.recv_timeout(Duration::from_millis(4)) {
            Ok(reply) => Some(reply),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(_) => None,
        };
        let keep = CURRENT.with(|s| {
            let mut slot = s.borrow_mut();
            let Some(active) = slot.as_mut() else {
                return false;
            };
            if !active.visible() {
                return false;
            }
            if let Some(reply) = request {
                if active.keys.cancelled {
                    let _ = reply.send(json!({"cancelled":true}));
                    return false;
                }
                active.refreshed = Instant::now();
                let k = active.keys.latest.take();
                let label = k.and_then(Key::label);
                let result = json!({
                    "active":true,"mods":active.keys.mask(),
                    "shortcut":label,"unsupported":k.is_some()&&label.is_none()
                });
                return reply.send(result).is_ok();
            }
            true
        });
        if !keep {
            break;
        }
    }
    CURRENT.with(|s| s.replace(None));
    unsafe {
        UnhookWindowsHookEx(hook);
    }
}
#[derive(Default)]
pub struct Guard {
    worker: Option<(String, Sender<Poll>)>,
}
impl Guard {
    pub fn handle(&mut self, op: &str, id: &str) -> Value {
        let off = json!({"active":false});
        if id.len() != 16 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
            return off;
        }
        let same = self.worker.as_ref().is_some_and(|(key, _)| key == id);
        if op == "stop" {
            if same {
                self.worker = None
            }
            return off;
        }
        if op != "arm" {
            return off;
        }
        if !same {
            self.worker = None;
            let (tx, rx) = mpsc::channel();
            let token = id.to_string();
            thread::spawn(move || run(token, rx));
            self.worker = Some((id.to_string(), tx));
        }
        let (send, reply) = mpsc::channel();
        if let Some((_, worker)) = &self.worker
            && worker.send(send).is_ok()
            && let Ok(data) = reply.recv_timeout(Duration::from_millis(120))
        {
            return data;
        }
        self.worker = None;
        off
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escape_immediately_disarms() {
        let mut k = Chord::default();
        assert!(k.process(162, false));
        assert!(!k.process(27, false));
        assert!(!k.process(65, false));
        assert!(k.cancelled && k.latest.is_none());
    }
    #[test]
    fn consecutive_ctrl_and_balanced_releases() {
        let mut keys = Chord::default();
        assert!(!keys.process(65, false));
        assert!(!keys.process(65, true));
        assert!(keys.latest.is_none());
        assert!(keys.process(162, false));
        for v in [74, 75] {
            assert!(keys.process(v, false));
            assert_eq!(keys.latest.take(), Some(Key(2, v)));
            assert!(keys.process(v, false));
            assert!(keys.latest.is_none());
            assert!(keys.process(v, true));
        }
        assert!(keys.process(163, false));
        assert!(keys.process(162, true));
        assert_eq!(keys.mask(), 2);
        assert!(keys.process(160, false));
        assert!(keys.process(65, false));
        assert_eq!(keys.latest.take(), Some(Key(6, 65)));
        assert!(keys.process(163, true));
        assert!(keys.process(160, true));
        assert!(keys.process(65, true));
        assert_eq!(keys.mask(), 0);
    }
    #[test]
    fn preheld_ctrl_does_not_stick() {
        let mut k = Chord::default();
        k.inherited[0] = true;
        k.down[0] = true;
        assert!(k.process(65, false));
        assert!(!k.process(162, true));
        assert!(k.process(65, true));
        assert_eq!(k.mask(), 0);
    }
}
