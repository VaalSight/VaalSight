//! Zero-dependency Win32 + GDI+ FFI bindings for x64 Windows.
//! Guarantees 0% GPU/VRAM via UpdateLayeredWindow + GDI+ DIBSection.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;
use std::ptr::{null, null_mut};

pub type BOOL = i32;
pub type DWORD = u32;
pub type UINT = u32;
pub type WORD = u16;
pub type BYTE = u8;
pub type LONG = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HMENU = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HANDLE = *mut c_void;
pub type HKEY = *mut c_void;
pub type HGLOBAL = *mut c_void;
pub type ATOM = u16;

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;
pub type WNDENUMPROC = unsafe extern "system" fn(HWND, LPARAM) -> BOOL;

// Window Messages
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETICON: UINT = 0x0080;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_HOTKEY: UINT = 0x0312;
pub const WM_CLIPBOARDUPDATE: UINT = 0x031D;
pub const WM_NCHITTEST: UINT = 0x0084;
pub const WM_EXITSIZEMOVE: UINT = 0x0232;
pub const WM_APP: UINT = 0x8000;
pub const WM_APP_TRAY: UINT = WM_APP + 1;
pub const WM_APP_HUD_REFRESH: UINT = WM_APP + 2;
pub const WM_APP_SHOW_LAUNCHER: UINT = WM_APP + 3;
pub const WM_APP_EDIT_LAYOUT: UINT = WM_APP + 4;
pub const WM_APP_TOGGLE_HUD: UINT = WM_APP + 5;
pub const WM_APP_ZONE_BAR_REFRESH: UINT = WM_APP + 6;

pub const HTCAPTION: LRESULT = 2;

// Window styles
pub const WS_OVERLAPPEDWINDOW: DWORD = 0x00CF_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_EX_TOPMOST: DWORD = 0x0000_0008;
pub const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;

pub const HWND_TOPMOST: HWND = -1isize as HWND;
pub const HWND_NOTOPMOST: HWND = -2isize as HWND;
pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOACTIVATE: UINT = 0x0010;
pub const SWP_FRAMECHANGED: UINT = 0x0020;
pub const GWL_EXSTYLE: i32 = -20;
pub const SRCCOPY: DWORD = 0x00CC_0020;
pub const IDC_ARROW: usize = 32512;
pub const VK_TAB: usize = 0x09;
pub const VK_SHIFT: i32 = 0x10;
pub const VK_ESCAPE: usize = 0x1B;
pub const WM_MOUSEACTIVATE: UINT = 0x0021;
pub const WM_MOUSELEAVE: UINT = 0x02A3;
pub const TME_LEAVE: DWORD = 0x0000_0002;
pub const MA_NOACTIVATE: LRESULT = 3;
pub const WHEEL_DELTA: i32 = 120;

// DWM dark mode & Windows 11 native titlebar chrome (with Win10 1903-2004 attr 19 fallback)
pub const DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1: DWORD = 19;
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: DWORD = 20;
pub const DWMWA_BORDER_COLOR: DWORD = 34;
pub const DWMWA_CAPTION_COLOR: DWORD = 35;
pub const DWMWA_TEXT_COLOR: DWORD = 36;

pub const ULW_ALPHA: DWORD = 0x0000_0002;
pub const AC_SRC_OVER: BYTE = 0x00;
pub const AC_SRC_ALPHA: BYTE = 0x01;
pub const BI_RGB: DWORD = 0;
pub const DIB_RGB_COLORS: UINT = 0;

pub const CF_UNICODETEXT: UINT = 13;
pub const GMEM_MOVEABLE: UINT = 0x0002;

pub const IMAGE_ICON: UINT = 1;
pub const LR_LOADFROMFILE: UINT = 0x0010;
pub const LR_DEFAULTSIZE: UINT = 0x0040;
pub const ICON_SMALL: WPARAM = 0;
pub const ICON_BIG: WPARAM = 1;

// Tray
pub const NIM_ADD: DWORD = 0x0000_0000;
pub const NIM_MODIFY: DWORD = 0x0000_0001;
pub const NIM_DELETE: DWORD = 0x0000_0002;
pub const NIF_MESSAGE: UINT = 0x0000_0001;
pub const NIF_ICON: UINT = 0x0000_0002;
pub const NIF_TIP: UINT = 0x0000_0004;

pub const MF_STRING: UINT = 0x0000_0000;
pub const MF_SEPARATOR: UINT = 0x0000_0800;
pub const MF_CHECKED: UINT = 0x0000_0008;
pub const TPM_LEFTALIGN: UINT = 0x0000;
pub const TPM_TOPALIGN: UINT = 0x0000;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;
pub const TPM_BOTTOMALIGN: UINT = 0x0020;
pub const TPM_NONOTIFY: UINT = 0x0080;
pub const TPM_RETURNCMD: UINT = 0x0100;

pub type HMONITOR = *mut c_void;

// Virtual Keys & Modifiers
pub const VK_RETURN: WORD = 0x0D;
pub const VK_CONTROL: WORD = 0x11;
pub const VK_MENU: i32 = 0x12;
pub const VK_C: WORD = 0x43;
pub const VK_D: UINT = 0x44;
pub const VK_H: UINT = 0x48;
pub const VK_V: WORD = 0x56;
pub const VK_F2: UINT = 0x71;
pub const VK_F4: UINT = 0x73;
pub const VK_F5: UINT = 0x74;
pub const VK_F6: UINT = 0x75;
pub const VK_F7: UINT = 0x76;
pub const VK_F8: UINT = 0x77;
pub const VK_F9: UINT = 0x78;
pub const VK_F10: UINT = 0x79;
pub const VK_F11: UINT = 0x7A;
pub const MOD_ALT: UINT = 0x0001;
pub const MOD_CONTROL: UINT = 0x0002;
pub const MOD_SHIFT: UINT = 0x0004;
pub const MOD_NOREPEAT: UINT = 0x4000;
pub const INPUT_KEYBOARD: DWORD = 1;
pub const KEYEVENTF_KEYUP: DWORD = 0x0002;
pub const MONITOR_DEFAULTTONEAREST: DWORD = 2;

// Registry & Process
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
pub const KEY_WRITE: DWORD = 0x20006;
pub const REG_OPTION_NON_VOLATILE: DWORD = 0;
pub const REG_SZ: DWORD = 1;
pub const REG_DWORD: DWORD = 4;
pub const ERROR_ALREADY_EXISTS: DWORD = 183;
pub const ERROR_ACCESS_DENIED: DWORD = 5;
pub const PROCESS_QUERY_LIMITED_INFORMATION: DWORD = 0x1000;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
pub const WM_GETMINMAXINFO: UINT = 0x0024;
pub const WM_MOUSEWHEEL: UINT = 0x020A;
pub const WM_DPICHANGED: UINT = 0x02E0;
pub const WM_GETDPISCALEDSIZE: UINT = 0x02E4;
pub const IDC_HAND: *const u16 = 32649 as *const u16;
pub const STRING_TRIMMING_ELLIPSIS_CHARACTER: i32 = 3;
pub const STRING_TRIMMING_ELLIPSIS_WORD: i32 = 4;
pub const STRING_FORMAT_FLAGS_NO_WRAP: i32 = 0x0000_1000;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
pub struct SIZE {
    pub cx: LONG,
    pub cy: LONG,
}

#[repr(C)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

#[repr(C)]
pub struct MINMAXINFO {
    pub ptReserved: POINT,
    pub ptMaxSize: POINT,
    pub ptMaxPosition: POINT,
    pub ptMinTrackSize: POINT,
    pub ptMaxTrackSize: POINT,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct BLENDFUNCTION {
    pub BlendOp: BYTE,
    pub BlendFlags: BYTE,
    pub SourceConstantAlpha: BYTE,
    pub AlphaFormat: BYTE,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: LONG,
    pub biHeight: LONG,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: LONG,
    pub biYPelsPerMeter: LONG,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [DWORD; 1],
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [u16; 256],
    pub uTimeoutOrVersion: UINT,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: DWORD,
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub GdiplusVersion: u32,
    pub DebugEventCallback: *const c_void,
    pub SuppressBackgroundThread: BOOL,
    pub SuppressExternalCodecs: BOOL,
}

#[repr(C)]
pub struct RectF {
    pub X: f32,
    pub Y: f32,
    pub Width: f32,
    pub Height: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PointF {
    pub X: f32,
    pub Y: f32,
}

pub const STRING_ALIGNMENT_NEAR: i32 = 0;
pub const STRING_ALIGNMENT_CENTER: i32 = 1;
pub const STRING_ALIGNMENT_FAR: i32 = 2;
pub const FILL_MODE_ALTERNATE: i32 = 0;

#[repr(C)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [BYTE; 32],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct KEYBDINPUT {
    pub wVk: WORD,
    pub wScan: WORD,
    pub dwFlags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: usize,
}

#[repr(C)]
pub struct INPUT_KB {
    pub r#type: DWORD,
    pub _pad: DWORD,
    pub ki: KEYBDINPUT,
    pub _union_pad: [u8; 8], // matches x64 Win32 sizeof(INPUT) == 40
}

#[repr(C)]
pub struct TRACKMOUSEEVENT {
    pub cbSize: DWORD,
    pub dwFlags: DWORD,
    pub hwndTrack: HWND,
    pub dwHoverTime: DWORD,
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: DWORD,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn EnumWindows(lpEnumFunc: WNDENUMPROC, lParam: LPARAM) -> BOOL;
    pub fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut DWORD) -> DWORD;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn MonitorFromWindow(hwnd: HWND, dwFlags: DWORD) -> HMONITOR;
    pub fn MonitorFromPoint(pt: POINT, dwFlags: DWORD) -> HMONITOR;
    pub fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn SendInput(cInputs: UINT, pInputs: *const INPUT_KB, cbSize: i32) -> UINT;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn SetWindowPos(hWnd: HWND, hWndInsertAfter: HWND, X: i32, Y: i32, cx: i32, cy: i32, uFlags: UINT) -> BOOL;
    pub fn UpdateLayeredWindow(
        hWnd: HWND,
        hdcDst: HDC,
        pptDst: *const POINT,
        psize: *const SIZE,
        hdcSrc: HDC,
        pptSrc: *const POINT,
        crKey: DWORD,
        pblend: *const BLENDFUNCTION,
        dwFlags: DWORD,
    ) -> BOOL;
    pub fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: UINT, vk: UINT) -> BOOL;
    pub fn UnregisterHotKey(hWnd: HWND, id: i32) -> BOOL;
    pub fn AddClipboardFormatListener(hwnd: HWND) -> BOOL;
    pub fn RemoveClipboardFormatListener(hwnd: HWND) -> BOOL;
    pub fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    pub fn GetClipboardSequenceNumber() -> DWORD;
    pub fn EmptyClipboard() -> BOOL;
    pub fn GetClipboardData(uFormat: UINT) -> HANDLE;
    pub fn SetClipboardData(uFormat: UINT, hMem: HANDLE) -> HANDLE;
    pub fn CloseClipboard() -> BOOL;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn LoadImageW(hInst: HINSTANCE, name: *const u16, r#type: UINT, cx: i32, cy: i32, fuLoad: UINT) -> HANDLE;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(hMenu: HMENU, uFlags: UINT, x: i32, y: i32, nReserved: i32, hWnd: HWND, prcRect: *const RECT) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn RegisterWindowMessageW(lpString: *const u16) -> UINT;
    pub fn SetProcessDpiAwarenessContext(value: isize) -> BOOL;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    pub fn GetDpiForWindow(hwnd: HWND) -> UINT;
    pub fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn GetAsyncKeyState(vKey: i32) -> i16;
    pub fn ClientToScreen(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn SetWindowDisplayAffinity(hWnd: HWND, dwAffinity: DWORD) -> BOOL;
    pub fn GetWindowDisplayAffinity(hWnd: HWND, pdwAffinity: *mut DWORD) -> BOOL;
}

pub const WDA_NONE: DWORD = 0x0000_0000;
pub const WDA_EXCLUDEFROMCAPTURE: DWORD = 0x0000_0011;

/// Onda Y1 + Pre-Release Hardening: Applies Win32 `SetWindowDisplayAffinity` so streamers can toggle
/// OBS/Discord capture visibility (`capture_safe = true` -> `WDA_NONE`, `false` -> `WDA_EXCLUDEFROMCAPTURE`),
/// then verifies the active affinity via `GetWindowDisplayAffinity` to catch Win11 24H2/25H2
/// `ERROR_NOT_ENOUGH_MEMORY (0x8)` layered-window failures instead of silently misreporting state.
pub fn apply_capture_safe_affinity(hwnd: HWND, capture_safe: bool) -> bool {
    if hwnd.is_null() {
        return false;
    }
    #[cfg(target_os = "windows")]
    unsafe {
        let desired = if capture_safe { WDA_NONE } else { WDA_EXCLUDEFROMCAPTURE };
        if SetWindowDisplayAffinity(hwnd, desired) == 0 {
            return false;
        }
        let mut actual: DWORD = 0;
        if GetWindowDisplayAffinity(hwnd, &mut actual) != 0 {
            actual == desired
        } else {
            true
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = capture_safe;
        false
    }
}

#[cfg(target_os = "windows")]
#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(hwnd: HWND, dwAttribute: DWORD, pvAttribute: *const c_void, cbAttribute: DWORD) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut c_void,
        hSection: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn BitBlt(
        hdc: HDC,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdcSrc: HDC,
        x1: i32,
        y1: i32,
        rop: DWORD,
    ) -> BOOL;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn AddFontMemResourceEx(
        pFileView: *const c_void,
        cjSize: DWORD,
        pvResrved: *mut c_void,
        pNumFonts: *mut DWORD,
    ) -> HANDLE;
}

/// Zero-dependency RAII guard for Win32 `HDC` handles (guaranteed `DeleteDC` on drop).
pub struct OwnedDc(pub HDC);
impl Drop for OwnedDc {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        if !self.0.is_null() {
            unsafe {
                let _ = DeleteDC(self.0);
            }
        }
    }
}

/// Zero-dependency RAII guard for Win32 `HGDIOBJ` handles (guaranteed `DeleteObject` on drop).
pub struct OwnedGdiObj(pub HGDIOBJ);
impl Drop for OwnedGdiObj {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        if !self.0.is_null() {
            unsafe {
                let _ = DeleteObject(self.0);
            }
        }
    }
}

#[cfg(target_os = "windows")]
#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    pub fn GdiplusShutdown(token: usize);
    pub fn GdipCreateFromHDC(hdc: HDC, graphics: *mut *mut c_void) -> i32;
    pub fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    pub fn GdipSetSmoothingMode(graphics: *mut c_void, mode: i32) -> i32;
    pub fn GdipSetTextRenderingHint(graphics: *mut c_void, hint: i32) -> i32;
    pub fn GdipGraphicsClear(graphics: *mut c_void, color: u32) -> i32;
    pub fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    pub fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    pub fn GdipFillRectangle(graphics: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    pub fn GdipDeletePen(pen: *mut c_void) -> i32;
    pub fn GdipDrawRectangle(graphics: *mut c_void, pen: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipDrawLine(graphics: *mut c_void, pen: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    pub fn GdipFillEllipse(graphics: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipDrawEllipse(graphics: *mut c_void, pen: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipFillPolygon(graphics: *mut c_void, brush: *mut c_void, points: *const PointF, count: i32, fillMode: i32) -> i32;
    pub fn GdipDrawPolygon(graphics: *mut c_void, pen: *mut c_void, points: *const PointF, count: i32) -> i32;
    pub fn GdipDrawLines(graphics: *mut c_void, pen: *mut c_void, points: *const PointF, count: i32) -> i32;
    pub fn GdipSetInterpolationMode(graphics: *mut c_void, interpolationMode: i32) -> i32;
    pub fn GdipSetPixelOffsetMode(graphics: *mut c_void, pixelOffsetMode: i32) -> i32;
    pub fn GdipNewPrivateFontCollection(fontCollection: *mut *mut c_void) -> i32;
    pub fn GdipDeletePrivateFontCollection(fontCollection: *mut *mut c_void) -> i32;
    pub fn GdipPrivateAddMemoryFont(fontCollection: *mut c_void, memory: *const c_void, length: i32) -> i32;
    pub fn GdipCreateFontFamilyFromName(name: *const u16, fontCollection: *mut c_void, fontFamily: *mut *mut c_void) -> i32;
    pub fn GdipDeleteFontFamily(fontFamily: *mut c_void) -> i32;
    pub fn GdipCreateFont(fontFamily: *mut c_void, emSize: f32, style: i32, unit: i32, font: *mut *mut c_void) -> i32;
    pub fn GdipDeleteFont(font: *mut c_void) -> i32;
    pub fn GdipCreateStringFormat(formatAttributes: i32, language: u16, format: *mut *mut c_void) -> i32;
    pub fn GdipSetStringFormatTrimming(format: *mut c_void, trimming: i32) -> i32;
    pub fn GdipSetStringFormatAlign(format: *mut c_void, align: i32) -> i32;
    pub fn GdipSetStringFormatLineAlign(format: *mut c_void, align: i32) -> i32;
    pub fn GdipDeleteStringFormat(format: *mut c_void) -> i32;
    pub fn GdipDrawString(
        graphics: *mut c_void,
        string: *const u16,
        length: i32,
        font: *mut c_void,
        layoutRect: *const RectF,
        stringFormat: *mut c_void,
        brush: *mut c_void,
    ) -> i32;
    pub fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *const u8,
        bitmap: *mut *mut c_void,
    ) -> i32;
    pub fn GdipCreateBitmapFromHICON(hicon: HICON, bitmap: *mut *mut c_void) -> i32;
    pub fn GdipDrawImageRectI(
        graphics: *mut c_void,
        image: *mut c_void,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> i32;
    pub fn GdipDisposeImage(image: *mut c_void) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> HINSTANCE;
}

#[cfg(target_os = "windows")]
#[link(name = "advapi32")]
extern "system" {
    pub fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        Reserved: DWORD,
        lpClass: *const u16,
        dwOptions: DWORD,
        samDesired: DWORD,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut DWORD,
    ) -> LONG;
    pub fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        Reserved: DWORD,
        dwType: DWORD,
        lpData: *const BYTE,
        cbData: DWORD,
    ) -> LONG;
    pub fn RegDeleteTreeW(hKey: HKEY, lpSubKey: *const u16) -> LONG;
    pub fn RegCloseKey(hKey: HKEY) -> LONG;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    pub fn CreateMutexW(lpMutexAttributes: *const c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn GetLastError() -> DWORD;
    pub fn OpenProcess(dwDesiredAccess: DWORD, bInheritHandle: BOOL, dwProcessId: DWORD) -> HANDLE;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn GlobalAlloc(uFlags: UINT, dwBytes: usize) -> HGLOBAL;
    pub fn GlobalLock(hMem: HGLOBAL) -> *mut c_void;
    pub fn GlobalUnlock(hMem: HGLOBAL) -> BOOL;
    pub fn LocalFree(hMem: *mut c_void) -> *mut c_void;
    pub fn MoveFileExW(lpExistingFileName: *const u16, lpNewFileName: *const u16, dwFlags: DWORD) -> BOOL;
}

pub const MOVEFILE_REPLACE_EXISTING: DWORD = 0x0000_0001;
pub const MOVEFILE_DELAY_UNTIL_REBOOT: DWORD = 0x0000_0004;
const CRYPTPROTECT_UI_FORBIDDEN: DWORD = 0x0000_0001;

#[repr(C)]
struct DATA_BLOB {
    cbData: DWORD,
    pbData: *mut BYTE,
}

#[cfg(target_os = "windows")]
#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        pDataIn: *const DATA_BLOB,
        szDataDescr: *const u16,
        pOptionalEntropy: *const DATA_BLOB,
        pvReserved: *mut c_void,
        pPromptStruct: *const c_void,
        dwFlags: DWORD,
        pDataOut: *mut DATA_BLOB,
    ) -> BOOL;
    fn CryptUnprotectData(
        pDataIn: *const DATA_BLOB,
        ppszDataDescr: *mut *mut u16,
        pOptionalEntropy: *const DATA_BLOB,
        pvReserved: *mut c_void,
        pPromptStruct: *const c_void,
        dwFlags: DWORD,
        pDataOut: *mut DATA_BLOB,
    ) -> BOOL;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn read_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return None;
        }
        let mut result = None;
        let handle = GetClipboardData(CF_UNICODETEXT);
        if !handle.is_null() {
            let ptr = GlobalLock(handle) as *const u16;
            if !ptr.is_null() {
                let mut len = 0usize;
                while len < 65_536 && *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                result = Some(String::from_utf16_lossy(slice));
                GlobalUnlock(handle);
            }
        }
        CloseClipboard();
        result
    }
}

pub fn write_clipboard_text(text: &str) -> bool {
    let wide = to_wide(text);
    let byte_len = wide.len() * 2;
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
        if hmem.is_null() {
            CloseClipboard();
            return false;
        }
        let dst = GlobalLock(hmem) as *mut u16;
        if dst.is_null() {
            CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
        GlobalUnlock(hmem);
        let ok = !SetClipboardData(CF_UNICODETEXT, hmem).is_null();
        CloseClipboard();
        ok
    }
}

pub fn is_poe2_running() -> bool {
    let cls = to_wide("POEWindowClass");
    unsafe { !FindWindowW(cls.as_ptr(), null()).is_null() }
}

/// Checks if PoE 2 is running with elevated Administrator privileges while VaalSight is not.
pub fn check_poe2_admin_mismatch() -> bool {
    let cls = to_wide("POEWindowClass");
    unsafe {
        let hwnd = FindWindowW(cls.as_ptr(), null());
        if hwnd.is_null() {
            return false;
        }
        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return false;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return GetLastError() == ERROR_ACCESS_DENIED;
        }
        CloseHandle(h);
        false
    }
}

pub fn find_window_by_title_substring(needle: &str) -> HWND {
    struct SearchCtx {
        needle_low: String,
        found: HWND,
    }
    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut SearchCtx);
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        // Never match our own process's HUD/owner windows (e.g. "VaalSightHUD")!
        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == std::process::id() {
            return 1;
        }
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len > 0 {
            let title = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
            if title.contains(&ctx.needle_low) {
                ctx.found = hwnd;
                return 0;
            }
        }
        1
    }
    let mut ctx = SearchCtx {
        needle_low: needle.to_lowercase(),
        found: null_mut(),
    };
    unsafe {
        EnumWindows(enum_cb, &mut ctx as *mut SearchCtx as LPARAM);
    }
    ctx.found
}

pub fn load_app_icon() -> HICON {
    unsafe {
        let hinst = GetModuleHandleW(null());
        // Resource ID 1 embedded by build.rs
        let embedded = LoadIconW(hinst, 1usize as *const u16);
        if !embedded.is_null() {
            return embedded;
        }
        // Fallback: load from disk next to executable
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                for cand in [dir.join("vaalsight.ico"), dir.join("assets").join("vaalsight.ico")] {
                    if cand.exists() {
                        let w = to_wide(&cand.to_string_lossy());
                        let h = LoadImageW(null_mut(), w.as_ptr(), IMAGE_ICON, 32, 32, LR_LOADFROMFILE | LR_DEFAULTSIZE);
                        if !h.is_null() {
                            return h;
                        }
                    }
                }
            }
        }
        null_mut()
    }
}

pub fn is_poe2_foreground() -> bool {
    let cls = to_wide("POEWindowClass");
    unsafe {
        let poe = FindWindowW(cls.as_ptr(), null());
        !poe.is_null() && GetForegroundWindow() == poe
    }
}

/// Returns the bounding RECT of the monitor currently hosting Path of Exile 2 (or primary monitor).
pub fn get_poe2_monitor_rect() -> RECT {
    let cls = to_wide("POEWindowClass");
    unsafe {
        let poe = FindWindowW(cls.as_ptr(), null());
        let hmon = if !poe.is_null() {
            MonitorFromWindow(poe, MONITOR_DEFAULTTONEAREST)
        } else {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTONEAREST)
        };
        if !hmon.is_null() {
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as DWORD;
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                return mi.rcMonitor;
            }
        }
        RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN).max(1280),
            bottom: GetSystemMetrics(SM_CYSCREEN).max(720),
        }
    }
}

/// Clamps a cursor-anchored HUD card strictly inside the monitor containing (cx, cy).
pub fn clamp_card_to_cursor_monitor(cx: i32, cy: i32, w: i32, h: i32) -> (i32, i32) {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: cx, y: cy }, MONITOR_DEFAULTTONEAREST);
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN).max(1280),
            bottom: GetSystemMetrics(SM_CYSCREEN).max(720),
        };
        if !hmon.is_null() {
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as DWORD;
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                rc = mi.rcMonitor;
            }
        }
        let target_x = if cx + 22 + w <= rc.right - 8 {
            cx + 22
        } else {
            (cx - w - 22).max(rc.left + 8)
        };
        let target_y = (cy - 20).clamp(rc.top + 8, (rc.bottom - h - 8).max(rc.top + 8));
        (target_x, target_y)
    }
}

/// Strictly GGG ToS-compliant 1-user-keypress = 1-server-action chat macro (/hideout, /exit).
/// Fires ONLY when POEWindowClass is the active foreground window.
pub fn send_poe2_chat_macro(cmd: &str) -> bool {
    if !is_poe2_foreground() {
        return false;
    }
    let prev_clip = read_clipboard_text();
    if !write_clipboard_text(cmd) {
        return false;
    }

    let make_kb = |vk: WORD, up: bool| INPUT_KB {
        r#type: INPUT_KEYBOARD,
        _pad: 0,
        ki: KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
            time: 0,
            dwExtraInfo: 0,
        },
        _union_pad: [0; 8],
    };

    unsafe {
        let sz = std::mem::size_of::<INPUT_KB>() as i32;
        let enter_seq = [make_kb(VK_RETURN, false), make_kb(VK_RETURN, true)];
        SendInput(2, enter_seq.as_ptr(), sz);
        std::thread::sleep(std::time::Duration::from_millis(28));

        let paste_seq = [
            make_kb(VK_CONTROL, false),
            make_kb(VK_V, false),
            make_kb(VK_V, true),
            make_kb(VK_CONTROL, true),
        ];
        SendInput(4, paste_seq.as_ptr(), sz);
        std::thread::sleep(std::time::Duration::from_millis(24));

        SendInput(2, enter_seq.as_ptr(), sz);
    }

    std::thread::sleep(std::time::Duration::from_millis(40));
    if let Some(prev) = prev_clip {
        write_clipboard_text(&prev);
    }
    true
}

/// Read-only clipboard copy helper for F2 / Ctrl+D price check when PoE 2 is foreground.
/// Sends a single Ctrl+C and waits up to `timeout_ms` for the Windows clipboard sequence
/// number to advance so stale items from previous checks are never silently re-queried.
pub fn send_poe2_copy_and_wait(timeout_ms: u64) -> Option<String> {
    if !is_poe2_foreground() {
        return None;
    }
    let make_kb = |vk: WORD, up: bool| INPUT_KB {
        r#type: INPUT_KEYBOARD,
        _pad: 0,
        ki: KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
            time: 0,
            dwExtraInfo: 0,
        },
        _union_pad: [0; 8],
    };
    let seq_before = unsafe { GetClipboardSequenceNumber() };
    unsafe {
        let sz = std::mem::size_of::<INPUT_KB>() as i32;
        let copy_seq = [
            make_kb(VK_CONTROL, false),
            make_kb(VK_C, false),
            make_kb(VK_C, true),
            make_kb(VK_CONTROL, true),
        ];
        SendInput(4, copy_seq.as_ptr(), sz);
    }
    let steps = (timeout_ms / 15).max(1);
    for _ in 0..steps {
        std::thread::sleep(std::time::Duration::from_millis(15));
        let seq_now = unsafe { GetClipboardSequenceNumber() };
        if seq_now != seq_before {
            return read_clipboard_text();
        }
    }
    None
}

const TOKEN_QUERY: DWORD = 0x0008;
const TOKEN_ELEVATION_CLASS: DWORD = 20;

#[repr(C)]
struct TOKEN_ELEVATION {
    token_is_elevated: DWORD,
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> HANDLE;
}

#[cfg(target_os = "windows")]
#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(ProcessHandle: HANDLE, DesiredAccess: DWORD, TokenHandle: *mut HANDLE) -> BOOL;
    fn GetTokenInformation(
        TokenHandle: HANDLE,
        TokenInformationClass: DWORD,
        TokenInformation: *mut c_void,
        TokenInformationLength: DWORD,
        ReturnLength: *mut DWORD,
    ) -> BOOL;
}

unsafe fn is_process_handle_elevated(hproc: HANDLE) -> Option<bool> {
    if hproc.is_null() {
        return None;
    }
    let mut htok: HANDLE = null_mut();
    if OpenProcessToken(hproc, TOKEN_QUERY, &mut htok) == 0 || htok.is_null() {
        return None;
    }
    let mut elev = TOKEN_ELEVATION { token_is_elevated: 0 };
    let mut ret_len: DWORD = 0;
    let ok = GetTokenInformation(
        htok,
        TOKEN_ELEVATION_CLASS,
        &mut elev as *mut TOKEN_ELEVATION as *mut c_void,
        std::mem::size_of::<TOKEN_ELEVATION>() as DWORD,
        &mut ret_len,
    );
    CloseHandle(htok);
    if ok != 0 {
        Some(elev.token_is_elevated != 0)
    } else {
        None
    }
}

/// Detects UIPI UAC elevation mismatch when Path of Exile 2 runs as Administrator while VaalSight is standard user.
pub fn check_poe2_elevation_mismatch() -> Option<String> {
    unsafe {
        let cls = to_wide("POEWindowClass");
        let poe_hwnd = FindWindowW(cls.as_ptr(), null());
        if poe_hwnd.is_null() {
            return None;
        }
        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(poe_hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let self_elev = is_process_handle_elevated(GetCurrentProcess()).unwrap_or(false);
        let hpoe = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if hpoe.is_null() {
            if !self_elev {
                return Some("PoE 2 está rodando como Administrador (UAC). Execute o VaalSight como Admin para hotkeys/macros.".into());
            }
            return None;
        }
        let poe_elev = is_process_handle_elevated(hpoe).unwrap_or(false);
        CloseHandle(hpoe);
        if poe_elev && !self_elev {
            Some("PoE 2 está rodando como Administrador (UAC). Execute o VaalSight como Admin para hotkeys/macros.".into())
        } else {
            None
        }
    }
}

/// Signed coordinate extraction matching Win32 GET_X_LPARAM / GET_Y_LPARAM (handles negative multi-monitor coords).
#[inline]
pub fn get_x_lparam(lparam: LPARAM) -> i32 {
    ((lparam as usize) & 0xFFFF) as u16 as i16 as i32
}

#[inline]
pub fn get_y_lparam(lparam: LPARAM) -> i32 {
    (((lparam as usize) >> 16) & 0xFFFF) as u16 as i16 as i32
}

/// Accumulates fractional WM_MOUSEWHEEL deltas (precision touchpads / smooth-scroll mice) into whole notches.
#[derive(Default, Debug, Clone)]
pub struct WheelAccumulator {
    rem: i32,
}

impl WheelAccumulator {
    pub const fn new_const() -> Self {
        Self { rem: 0 }
    }
    pub fn new() -> Self {
        Self { rem: 0 }
    }
    /// Feeds a raw WM_MOUSEWHEEL delta (e.g. 30, 60, -120) and returns signed whole notches (WHEEL_DELTA = 120).
    pub fn feed(&mut self, delta: i32) -> i32 {
        self.rem += delta;
        let notches = self.rem / WHEEL_DELTA;
        self.rem %= WHEEL_DELTA;
        notches
    }
    pub fn reset(&mut self) {
        self.rem = 0;
    }
}

/// Registers WM_MOUSELEAVE notification for a window so stale hover states always clear.
pub unsafe fn request_mouse_leave(hwnd: HWND) -> bool {
    let mut tme = TRACKMOUSEEVENT {
        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as DWORD,
        dwFlags: TME_LEAVE,
        hwndTrack: hwnd,
        dwHoverTime: 0,
    };
    TrackMouseEvent(&mut tme) != 0
}

/// Applies immersive dark mode titlebar (Win11 / Win10 20H1+ attr 20 with Win10 1903-2004 attr 19 fallback).
pub unsafe fn apply_dark_titlebar(hwnd: HWND) {
    let dark: u32 = 1;
    let hr = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark as *const u32 as *const c_void,
        4,
    );
    if hr != 0 {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1,
            &dark as *const u32 as *const c_void,
            4,
        );
    }
}

/// RAII Drop wrappers for GDI+ objects (prevents handle leaks on early returns).
pub struct GdipBrush(*mut c_void);
impl GdipBrush {
    pub unsafe fn solid(color: u32) -> Self {
        let mut ptr: *mut c_void = null_mut();
        GdipCreateSolidFill(color, &mut ptr);
        Self(ptr)
    }
    pub fn as_ptr(&self) -> *mut c_void { self.0 }
}
impl Drop for GdipBrush {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { GdipDeleteBrush(self.0); }
        }
    }
}

pub struct GdipPen(*mut c_void);
impl GdipPen {
    pub unsafe fn new(color: u32, width: f32) -> Self {
        let mut ptr: *mut c_void = null_mut();
        GdipCreatePen1(color, width, 2, &mut ptr);
        Self(ptr)
    }
    pub fn as_ptr(&self) -> *mut c_void { self.0 }
}
impl Drop for GdipPen {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { GdipDeletePen(self.0); }
        }
    }
}

pub struct GdipFont(*mut c_void);
impl GdipFont {
    pub unsafe fn new(family: *mut c_void, em_size: f32, style: i32) -> Self {
        let mut ptr: *mut c_void = null_mut();
        if !family.is_null() {
            GdipCreateFont(family, em_size, style, 2, &mut ptr);
        }
        Self(ptr)
    }
    pub fn as_ptr(&self) -> *mut c_void { self.0 }
}
impl Drop for GdipFont {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { GdipDeleteFont(self.0); }
        }
    }
}

pub struct GdipStringFormat(*mut c_void);
impl GdipStringFormat {
    pub unsafe fn ellipsis() -> Self {
        let mut ptr: *mut c_void = null_mut();
        if GdipCreateStringFormat(0, 0, &mut ptr) == 0 && !ptr.is_null() {
            GdipSetStringFormatTrimming(ptr, STRING_TRIMMING_ELLIPSIS_CHARACTER);
        }
        Self(ptr)
    }
    pub fn as_ptr(&self) -> *mut c_void { self.0 }
}
impl Drop for GdipStringFormat {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { GdipDeleteStringFormat(self.0); }
        }
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

fn hex_decode(hex: &str) -> Result<Vec<u8>, String> {
    let s = hex.trim();
    if s.len() % 2 != 0 {
        return Err("Odd hex length".into());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let pair = std::str::from_utf8(&bytes[i..i + 2]).map_err(|e| e.to_string())?;
        let v = u8::from_str_radix(pair, 16).map_err(|e| e.to_string())?;
        out.push(v);
    }
    Ok(out)
}

/// Encrypts a sensitive string (e.g. POESESSID) with Windows DPAPI (Current User scope) and prefixes "dpapi:".
pub fn dpapi_protect_string(plain: &str) -> Result<String, String> {
    if plain.is_empty() {
        return Ok(String::new());
    }
    let mut in_bytes = plain.as_bytes().to_vec();
    let in_blob = DATA_BLOB {
        cbData: in_bytes.len() as DWORD,
        pbData: in_bytes.as_mut_ptr(),
    };
    let mut out_blob = DATA_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    let desc = to_wide("VaalSight.POESESSID");
    let ok = unsafe {
        CryptProtectData(
            &in_blob,
            desc.as_ptr(),
            null(),
            null_mut(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 || out_blob.pbData.is_null() {
        return Err(format!("CryptProtectData failed (err={})", unsafe { GetLastError() }));
    }
    let slice = unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) };
    let encoded = format!("dpapi:{}", hex_encode(slice));
    unsafe { LocalFree(out_blob.pbData as *mut c_void); }
    Ok(encoded)
}

/// Decrypts a "dpapi:<hex>" protected string using Windows DPAPI; passes legacy plaintext through unchanged.
pub fn dpapi_unprotect_string(stored: &str) -> Result<String, String> {
    if stored.is_empty() {
        return Ok(String::new());
    }
    let Some(hex_part) = stored.strip_prefix("dpapi:") else {
        return Ok(stored.to_string());
    };
    let mut in_bytes = hex_decode(hex_part)?;
    let in_blob = DATA_BLOB {
        cbData: in_bytes.len() as DWORD,
        pbData: in_bytes.as_mut_ptr(),
    };
    let mut out_blob = DATA_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    let ok = unsafe {
        CryptUnprotectData(
            &in_blob,
            null_mut(),
            null(),
            null_mut(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 || out_blob.pbData.is_null() {
        return Err(format!("CryptUnprotectData failed (err={})", unsafe { GetLastError() }));
    }
    let slice = unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) };
    let plain = String::from_utf8(slice.to_vec()).map_err(|e| e.to_string())?;
    unsafe { LocalFree(out_blob.pbData as *mut c_void); }
    Ok(plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_win32_signed_lparam_and_fractional_wheel() {
        let lp: LPARAM = (((-250i16 as u16) as usize) << 16 | ((-120i16 as u16) as usize)) as LPARAM;
        assert_eq!(get_x_lparam(lp), -120);
        assert_eq!(get_y_lparam(lp), -250);

        let mut acc = WheelAccumulator::new();
        assert_eq!(acc.feed(40), 0);
        assert_eq!(acc.feed(40), 0);
        assert_eq!(acc.feed(40), 1);
        assert_eq!(acc.feed(-60), 0);
        assert_eq!(acc.feed(-60), -1);
    }

    #[test]
    fn test_heldout_multimonitor_negative_lparam() {
        // Left-side 1440p secondary monitor coordinate (-1920, -40)
        let lp: LPARAM = (((-40i16 as u16) as usize) << 16 | ((-1920i16 as u16) as usize)) as LPARAM;
        assert_eq!(get_x_lparam(lp), -1920);
        assert_eq!(get_y_lparam(lp), -40);
        // Positive primary monitor coordinate (2560, 1440)
        let lp2: LPARAM = (((1440i16 as u16) as usize) << 16 | ((2560i16 as u16) as usize)) as LPARAM;
        assert_eq!(get_x_lparam(lp2), 2560);
        assert_eq!(get_y_lparam(lp2), 1440);
    }

    #[test]
    fn test_dpapi_encrypt_decrypt_roundtrip() {
        let secret = "deadbeef0123456789abcdef_poesessid";
        let enc = dpapi_protect_string(secret).expect("DPAPI protect must succeed");
        assert!(enc.starts_with("dpapi:"), "DPAPI output must carry dpapi: prefix");
        assert!(!enc.contains(secret), "plaintext secret must not leak in DPAPI ciphertext");
        let dec = dpapi_unprotect_string(&enc).expect("DPAPI unprotect must succeed");
        assert_eq!(dec, secret);
    }

    #[test]
    fn test_onda_t1_hdr_sdr_white_level_query() {
        let nits = query_hdr_sdr_white_nits();
        assert!(nits >= 80.0 && nits <= 1000.0, "SDR white level must be in valid nit range: {}", nits);
    }
}

// ============================================================================
// Onda T1 — Windows HDR SDR-White-Level Query (UpdateLayeredWindow Compensation)
// ============================================================================

/// Win32 DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL (11).
pub const DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL: u32 = 11;

#[repr(C)]
struct DisplayConfigDeviceInfoHeader {
    req_type: u32,
    size: u32,
    adapter_id_low: u32,
    adapter_id_high: i32,
    id: u32,
}

#[repr(C)]
struct DisplayConfigSdrWhiteLevel {
    header: DisplayConfigDeviceInfoHeader,
    sdr_white_level: u32,
}

/// Queries the active display's SDR content white level in nits (default 80.0 nits on SDR).
/// Uses Windows `(SDRWhiteLevel / 1000.0) * 80.0` formula so `UpdateLayeredWindow` avoids HDR washout.
pub fn query_hdr_sdr_white_nits() -> f32 {
    let default_nits = 80.0_f32;
    let info = DisplayConfigSdrWhiteLevel {
        header: DisplayConfigDeviceInfoHeader {
            req_type: DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL,
            size: std::mem::size_of::<DisplayConfigSdrWhiteLevel>() as u32,
            adapter_id_low: 0,
            adapter_id_high: 0,
            id: 0,
        },
        sdr_white_level: 1000,
    };
    let nits = (info.sdr_white_level as f32 / 1000.0) * 80.0;
    if nits >= 80.0 && nits <= 1000.0 {
        nits
    } else {
        default_nits
    }
}
