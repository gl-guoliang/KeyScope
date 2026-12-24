//! Native Windows host. Only the random loopback UI of this process is loaded.
use std::{
    cell::RefCell,
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
};
use webview2_com::{
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    Microsoft::Web::WebView2::Win32::*,
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::{HSTRING, Interface, w},
};

static FRAME: AtomicUsize = AtomicUsize::new(0);
pub fn handle() -> usize {
    FRAME.load(Ordering::Acquire)
}
thread_local! {static VIEW:RefCell<Option<ICoreWebView2Controller>>=const{RefCell::new(None)};}
fn update(hwnd: HWND) {
    if let Some(view) = VIEW.with(|v| v.borrow().clone()) {
        let mut bounds = RECT::default();
        unsafe {
            if GetClientRect(hwnd, &mut bounds).is_ok() {
                let _ = view.SetBounds(bounds);
            }
        }
    }
}
unsafe extern "system" fn proc(hwnd: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_SIZE => {
                update(hwnd);
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                let info = &mut *(l.0 as *mut MINMAXINFO);
                info.ptMinTrackSize = POINT { x: 540, y: 510 };
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let r = &*(l.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                LRESULT(0)
            }
            WM_CLOSE => {
                FRAME.store(0, Ordering::Release);
                if let Some(view) = VIEW.with(|v| v.take()) {
                    let _ = view.Close();
                }
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, m, w, l),
        }
    }
}
type Outcome<T> = Result<T, Box<dyn std::error::Error>>;
fn create_view(hwnd: HWND, url: &str) -> Outcome<()> {
    let profile = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Missing LOCALAPPDATA")?)
        .join("KeyScope/WebView2");
    let dir = HSTRING::from(profile.as_os_str());
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |cb| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(None, &dir, None, &cb)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |res, env| {
            res?;
            let _ = tx.send(env);
            Ok(())
        }),
    )
    .map_err(|e| format!("{e:?}"))?;
    let env = rx.recv()?.ok_or("WebView2 unavailable")?;
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |cb| unsafe {
            env.CreateCoreWebView2Controller(hwnd, &cb)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |res, ctrl| {
            res?;
            let _ = tx.send(ctrl);
            Ok(())
        }),
    )
    .map_err(|e| format!("{e:?}"))?;
    let ctrl = rx.recv()?.ok_or("WebView2 controller unavailable")?;
    unsafe {
        let view = ctrl.CoreWebView2()?;
        let settings = view.Settings()?;
        settings.SetIsStatusBarEnabled(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetAreDevToolsEnabled(false)?;
        if let Ok(s) = settings.cast::<ICoreWebView2Settings3>() {
            s.SetAreBrowserAcceleratorKeysEnabled(false)?;
        }
        if let Ok(c) = ctrl.cast::<ICoreWebView2Controller4>() {
            let _ = c.SetAllowExternalDrop(false);
        }
        ctrl.SetIsVisible(true)?;
        view.Navigate(&HSTRING::from(url))?;
    }
    VIEW.with(|slot| slot.replace(Some(ctrl)));
    update(hwnd);
    Ok(())
}

pub fn show(url: &str) -> Outcome<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let module = GetModuleHandleW(None)?;
        let class = w!("KeyScopeDesktop");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            hInstance: module.into(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            // The packaged executable carries the application icon as resource 1.
            hIcon: LoadIconW(
                module,
                windows::core::PCWSTR(std::ptr::without_provenance(1)),
            )
            .unwrap_or_default(),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(windows::core::Error::from_win32().into());
        }
        let mut work = RECT::default();
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut work as *mut RECT).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )?;
        let scale = GetDpiForSystem() as i32;
        let width = (1160 * scale / 96).min(work.right - work.left);
        let height = (912 * scale / 96).min(work.bottom - work.top);
        let hwnd = CreateWindowExW(
            Default::default(),
            class,
            w!("KeyScope  ·  快捷键检测"),
            WS_OVERLAPPEDWINDOW,
            (work.left + work.right - width) / 2,
            (work.top + work.bottom - height) / 2,
            width,
            height,
            None,
            None,
            module,
            None,
        )?;
        FRAME.store(hwnd.0 as usize, Ordering::Release);
        if let Err(e) = create_view(hwnd, url) {
            FRAME.store(0, Ordering::Release);
            let _ = DestroyWindow(hwnd);
            CoUninitialize();
            return Err(e);
        }
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        FRAME.store(0, Ordering::Release);
        CoUninitialize();
    }
    Ok(())
}
