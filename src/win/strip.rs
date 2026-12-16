//! The icon strip: a bar docked against a screen edge — by default the
//! Windows taskbar's, next to it — styled after the original FlexTaskbar bar:
//!
//! - start (left, or top on a side edge): **All** (every app, as a list);
//! - centre: the root categories (each with an arrow badge) and pinned apps;
//! - end: **Link** (add an app, file, URL or web app) and ⚙ (settings).
//!
//! On the left or right edge the bar stands upright and everything runs top
//! to bottom. Dragging the bar by an empty spot moves it to another edge.
//!
//! Resting the pointer on a category opens its flyout (see `flyout`). Pinned
//! apps launch with a click. Categories and apps can be dragged along the bar
//! to rearrange them (the order is `Config::bar_order`). The look — theme, colours, transparency, border,
//! corners, floating margin, width, sizes — comes from the Appearance
//! settings. The bar is a per-pixel-alpha layered window drawn with `canvas`.
//!
//! By default it reserves its screen space as an AppBar, so maximized windows
//! stop above it, and it hides while a full-screen app is in front.
//!
//! There is one bar per monitor the settings ask for (`Settings::strip_monitors`
//! — the main screen, every screen, or one chosen screen). Each is its own
//! window, docked and reserving space on its own monitor, and each keeps its
//! own DPI, icons and hover state. "The bar" elsewhere in the code means the
//! *active* one: the bar a message last arrived at, which is the one the
//! flyouts, the keyboard and screen readers follow.

use super::app;
use super::canvas::{self, Canvas};
use super::flyout;
use super::menu;
use super::theme;
use super::ui::{self, scale, wide};
use crate::anim;
use crate::appearance::{Appearance, AutoHide, Backdrop, Colors, DockWidth, HoverAnim};
use crate::autohide;
use crate::config::CustomApp;
use crate::striplayout::{self, BarLayout, Edge, Hit, Metrics, Slot};
use resvg::tiny_skia::Pixmap;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DeleteObject, EndPaint, FillRect,
    GetMonitorInfoW, HFONT, HGDIOBJ, InvalidateRect, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
    PAINTSTRUCT,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETSTATE, ABM_GETTASKBARPOS, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE,
    ABM_SETPOS, ABN_FULLSCREENAPP, ABN_POSCHANGED, ABN_STATECHANGE, ABS_AUTOHIDE, APPBARDATA, DragAcceptFiles,
    DragFinish, DragQueryFileW, HDROP, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, EVENT_OBJECT_CLOAKED,
    EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_UNCLOAKED, FindWindowExW, GWL_STYLE, GetClassNameW, GetCursorPos,
    GetForegroundWindow, GetSystemMetrics, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, HWND_TOPMOST,
    InsertMenuW, IsIconic, IsWindow, IsWindowVisible, KillTimer, MA_NOACTIVATE, MF_BYPOSITION, MF_GRAYED, MF_SEPARATOR,
    MF_STRING, OBJID_WINDOW, PostMessageW, RegisterClassW, SM_CXDRAG, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
    SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD,
    TPM_RIGHTALIGN, TPM_RIGHTBUTTON, TPM_TOPALIGN, TRACK_POPUP_MENU_FLAGS, TrackPopupMenuEx, WINDOW_EX_STYLE,
    WINEVENT_OUTOFCONTEXT, WM_APP, WM_CAPTURECHANGED, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_DROPFILES, WM_ERASEBKGND,
    WM_GETOBJECT, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_NULL, WM_PAINT, WM_RBUTTONUP,
    WM_TIMER, WNDCLASSW, WS_CAPTION, WS_EX_ACCEPTFILES, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, WS_THICKFRAME,
};
use windows::core::{PCWSTR, w};

const WM_APP_APPBAR: u32 = WM_APP + 20;
const WM_MOUSELEAVE: u32 = 0x02A3;
const TIMER_HOVER: usize = 1;
/// Animation frames (about 60 a second), only while something moves.
const TIMER_ANIM: usize = 2;
/// Auto-hide: the delay after the pointer leaves, and the slide/fade frames.
const TIMER_HIDE_DELAY: usize = 3;
const TIMER_HIDE_ANIM: usize = 4;
/// Look again for the full-screen app a bar is hidden for (see
/// [`fullscreen_check`]), so losing the shell's word that it has gone can't
/// cost the user their bar.
const TIMER_FULLSCREEN: usize = 5;
/// How often that check runs while a bar is hidden, in milliseconds.
const FULLSCREEN_RECHECK_MS: u32 = 1000;

const LEFT_ALL: usize = 0;
const RIGHT_LINK: usize = 0;
const RIGHT_SETTINGS: usize = 1;

#[derive(Clone, PartialEq)]
pub enum Item {
    Category(u64),
    App(String),
}

struct Strip {
    hwnd: HWND,
    tooltip: HWND,
    /// The monitor this bar is docked to: Windows' device name, and the
    /// monitor and work rectangles last seen for it.
    device: String,
    /// The backdrop this window was made for. A layered window can't take one
    /// and a window with one can't be layered, so changing this rebuilds the
    /// bar rather than restyling it.
    backdrop: Backdrop,
    mon: RECT,
    work: RECT,
    items: Vec<Item>,
    names: Vec<String>,
    layout: BarLayout,
    /// Bar-sized icons, keyed like the app's icon cache.
    icons: HashMap<String, Option<Pixmap>>,
    look: Appearance,
    colors: Colors,
    font: HFONT,
    dpi: u32,
    /// Window rectangle on screen.
    win: RECT,
    hover: Option<Hit>,
    /// The button whose flyout is open.
    open: Option<Hit>,
    tracking_leave: bool,
    reserved: bool,
    edge: Edge,
    tools: usize,
    /// Left button held on an item: (item index, position along the bar
    /// where it went down).
    press: Option<(usize, i32)>,
    /// Item being dragged, and the pointer's position along the bar.
    drag: Option<(usize, i32)>,
    /// Left button held on an empty spot: where it went down (client), and
    /// whether the bar is being dragged to another edge.
    bar_press: Option<(i32, i32)>,
    moving: bool,
    /// Hover animation: each visible icon's smoothed amount, the pointer's
    /// position along the bar (client), the icon it arrived on and when,
    /// and the time of the last frame.
    anim_levels: Vec<f32>,
    anim_pointer: Option<i32>,
    anim_enter: Option<(usize, std::time::Instant)>,
    anim_last: std::time::Instant,
    /// The frame timer is running (re-arming it would delay the next frame).
    anim_running: bool,
    /// The last drawing, moved or faded while auto-hiding without redrawing.
    /// Behind an `Rc` so it can be taken out of the list before being put on
    /// screen: see `present_frame_at` for why that matters.
    frame: Option<Rc<Pixmap>>,
    /// Auto-hide: how hidden the bar is (0 shown, 1 hidden), where it is
    /// heading, and the time of the last frame.
    hide: f32,
    hide_target: f32,
    hide_last: std::time::Instant,
    /// The bar's context menu is open (don't hide under it).
    menu_up: bool,
    /// The bar's window is hidden for a full-screen app on its monitor. This
    /// is not auto-hide: it happens whatever *Auto-hide* is set to, and the
    /// window is gone rather than slid aside (see [`fullscreen_check`]).
    full_screen: bool,
    /// Auto-hiding on the same edge as a Windows taskbar that hides itself:
    /// that taskbar's window and thickness. The bar then stays clear of the
    /// edge, so the taskbar can still be brought up, and shows and hides
    /// with it (see [`taskbar_moved`]). `None` otherwise.
    beside: Option<(HWND, i32)>,
    /// An app dragged out of a flyout is over the bar: where it would go.
    incoming: Option<striplayout::DropOn>,
}

thread_local! {
    /// One bar per monitor, in the order `monitors::chosen` gave them.
    static STRIPS: RefCell<Vec<Strip>> = const { RefCell::new(Vec::new()) };
    /// The active bar: the one a message last arrived at. Flyouts, the
    /// keyboard and screen readers all follow it.
    static ACTIVE: Cell<usize> = const { Cell::new(0) };
    static REPOSITIONING: Cell<bool> = const { Cell::new(false) };
    /// A display change is already on its way to the main window.
    static DISPLAY_PENDING: Cell<bool> = const { Cell::new(false) };
}

fn count() -> usize {
    STRIPS.with(|s| s.borrow().len())
}

/// A monitor was attached, detached or rearranged, so the set of bars may
/// need to change. Every bar gets the message and Windows sends several as a
/// topology change settles, so the work is asked for once and done from the
/// main window — a bar must not be destroyed from inside its own window proc.
fn display_changed() {
    if DISPLAY_PENDING.with(|p| p.get()) {
        return;
    }
    let posted = unsafe { PostMessageW(Some(app::main_hwnd()), app::WM_APP_DISPLAY, WPARAM(0), LPARAM(0)) }.is_ok();
    // Only wait for a message that is really coming, so a failed post can't
    // leave later display changes ignored for good.
    DISPLAY_PENDING.with(|p| p.set(posted));
    if !posted {
        reposition();
    }
}

/// The main window got round to the display change.
pub fn display_settled() {
    DISPLAY_PENDING.with(|p| p.set(false));
    apply_settings();
}

/// The active bar's index, kept inside the list in case bars went away since
/// it was set.
fn active() -> usize {
    let n = count();
    if n == 0 { 0 } else { ACTIVE.with(|a| a.get()).min(n - 1) }
}

fn index_of(h: HWND) -> Option<usize> {
    STRIPS.with(|s| s.borrow().iter().position(|st| st.hwnd == h))
}

/// Makes the bar at `h` the active one. Called as each message arrives, so
/// everything that follows works on the bar the user is dealing with.
fn activate(h: HWND) {
    if let Some(i) = index_of(h) {
        ACTIVE.with(|a| a.set(i));
    }
}

/// Makes the bar on the screen under the pointer active, so a hotkey opens
/// the bar the user is looking at. Falls back to leaving the active one be.
pub fn activate_at_cursor() {
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    let found = STRIPS.with(|s| {
        s.borrow()
            .iter()
            .position(|st| pt.x >= st.mon.left && pt.x < st.mon.right && pt.y >= st.mon.top && pt.y < st.mon.bottom)
    });
    if let Some(i) = found {
        ACTIVE.with(|a| a.set(i));
    }
}

/// The active bar's window.
fn hwnd() -> Option<HWND> {
    read(|s| s.hwnd)
}

/// The active bar, to change.
fn with<R>(f: impl FnOnce(&mut Strip) -> R) -> Option<R> {
    with_at(active(), f)
}

fn with_at<R>(i: usize, f: impl FnOnce(&mut Strip) -> R) -> Option<R> {
    STRIPS.with(|s| s.borrow_mut().get_mut(i).map(f))
}

/// The active bar, to read.
fn read<R>(f: impl FnOnce(&Strip) -> R) -> Option<R> {
    read_at(active(), f)
}

fn read_at<R>(i: usize, f: impl FnOnce(&Strip) -> R) -> Option<R> {
    STRIPS.with(|s| s.borrow().get(i).map(f))
}

/// The active bar, if it can be read without waiting. Screen readers ask at
/// any moment, including while the bars are being rebuilt.
fn try_read<R>(f: impl FnOnce(&Strip) -> R) -> Option<R> {
    STRIPS.with(|s| s.try_borrow().ok()?.get(active()).map(f))
}

/// Runs something for every bar, with the one it is working on made active so
/// the per-bar code below needs no changes.
fn for_each(mut f: impl FnMut(usize)) {
    let was = active();
    for i in 0..count() {
        ACTIVE.with(|a| a.set(i));
        f(i);
    }
    ACTIVE.with(|a| a.set(was.min(count().saturating_sub(1))));
}

/// The appearance settings and the colours they resolve to right now.
/// The look to draw with: the settings, adapted to Windows' high-contrast
/// theme and *Animation effects* setting.
pub fn current_look() -> (Appearance, Colors) {
    let mut look = app::with(|s| s.cfg.settings.appearance.clamped());
    if !theme::animations_on() {
        look = look.without_motion();
    }
    match theme::high_contrast() {
        Some(sc) => (look.for_high_contrast(), Colors::high_contrast(&sc)),
        None => {
            // A backdrop changes the window, not just the colours, so what it
            // settles (a lighter fill, no margin, no fading) is worked out
            // before anything is drawn or placed.
            let look = look.over_backdrop(super::backdrop::available());
            let colors = look.colors(theme::is_dark_cached());
            // With a backdrop the background is the glass DWM blurs through.
            let colors = if look.backdrop.on() { colors.over_backdrop() } else { colors };
            (look, colors)
        }
    }
}

// ---------------------------------------------------------------- lifecycle

/// Creates and removes bars so there is exactly one on each monitor the
/// settings ask for. Also called when monitors are attached or detached.
pub fn apply_settings() {
    let (show, want_monitors) = app::with(|s| (s.cfg.settings.show_strip, s.cfg.settings.strip_monitors.clone()));
    let want = if show { super::monitors::chosen(&want_monitors) } else { Vec::new() };

    let have: Vec<String> = STRIPS.with(|s| s.borrow().iter().map(|st| st.device.clone()).collect());
    let (drop, add) = crate::monitors::plan(&have, &want);

    // A screen in both lists keeps the bar it has, so attaching or detaching
    // one screen leaves the others alone.
    if !drop.is_empty() {
        flyout::close();
        let dropped: Vec<Strip> =
            STRIPS.with(|s| s.borrow_mut().extract_if(.., |st| drop.contains(&st.device)).collect());
        for st in dropped {
            discard(st);
        }
    }
    for screen in want.iter().filter(|s| add.contains(&s.device)) {
        create_on(screen);
    }
    // Bars stay in screen order, so "Screen 2" means the same bar every time.
    STRIPS.with(|s| {
        let mut b = s.borrow_mut();
        b.sort_by_key(|st| want.iter().position(|w| w.device == st.device).unwrap_or(usize::MAX));
    });
    if count() > 0 {
        apply_appearance();
    }
}

/// The appearance (or bar height / reservation) changed: rebuild everything.
pub fn apply_appearance() {
    if count() == 0 {
        return;
    }
    let (look, colors) = current_look();
    // The window itself has to change: rebuild rather than restyle.
    if read(|s| s.backdrop != look.backdrop).unwrap_or(false) {
        destroy();
        apply_settings();
        return;
    }
    flyout::close();
    for_each(|i| {
        with_at(i, |s| {
            if s.look.icon_size != look.icon_size {
                s.icons.clear();
            }
            if look.auto_hide == AutoHide::Off {
                // Turned off: back in view at once.
                s.hide = 0.0;
                s.hide_target = 0.0;
            }
            s.look = look.clone();
            s.colors = colors;
        });
        reposition_at(i);
    });
    schedule_hide();
    fullscreen_check();
}

/// Puts a bar on one monitor. The window class is registered once and shared.
fn create_on(screen: &crate::monitors::Screen) {
    let class = wide("FlexTaskbar.Strip");
    let (look, colors) = current_look();
    let hwnd = unsafe {
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc_),
            hInstance: app::instance(),
            lpszClassName: PCWSTR(class.as_ptr()),
            hCursor: windows::Win32::UI::WindowsAndMessaging::LoadCursorW(
                None,
                windows::Win32::UI::WindowsAndMessaging::IDC_ARROW,
            )
            .unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);
        // Start on its own monitor so the window gets that monitor's DPI.
        let wa = super::monitors::to_rect(screen.work);
        // A backdrop needs an ordinary composited window; without one the bar
        // is layered, which is what gives it per-pixel translucency.
        let layered = if look.backdrop.on() { WINDOW_EX_STYLE(0) } else { WS_EX_LAYERED };
        match CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_ACCEPTFILES | layered,
            PCWSTR(class.as_ptr()),
            w!("FlexTaskbar strip"),
            WS_POPUP,
            wa.left,
            wa.bottom - 48,
            ui::rect_w(&wa),
            48,
            None,
            None,
            Some(app::instance()),
            None,
        ) {
            Ok(h) => h,
            Err(_) => return,
        }
    };
    let tooltip = ui::tooltip_for(hwnd);
    let dpi = ui::dpi_of(hwnd);
    let strip = Strip {
        hwnd,
        tooltip,
        device: screen.device.clone(),
        backdrop: look.backdrop,
        mon: super::monitors::to_rect(screen.bounds),
        work: super::monitors::to_rect(screen.work),
        items: Vec::new(),
        names: Vec::new(),
        layout: striplayout::bar_layout(0, &empty_metrics(), 0, false),
        icons: HashMap::new(),
        look,
        colors,
        font: canvas::font(scale(13, dpi), false),
        dpi,
        win: RECT::default(),
        hover: None,
        open: None,
        tracking_leave: false,
        reserved: false,
        edge: Edge::Bottom,
        tools: 0,
        press: None,
        drag: None,
        incoming: None,
        bar_press: None,
        moving: false,
        anim_levels: Vec::new(),
        anim_pointer: None,
        anim_enter: None,
        anim_last: std::time::Instant::now(),
        anim_running: false,
        frame: None,
        hide: 0.0,
        hide_target: 0.0,
        hide_last: std::time::Instant::now(),
        menu_up: false,
        full_screen: false,
        beside: None,
    };
    let index = STRIPS.with(|s| {
        let mut b = s.borrow_mut();
        b.push(strip);
        b.len() - 1
    });
    // The new bar is the one the next few steps work on.
    ACTIVE.with(|a| a.set(index));
    unsafe {
        DragAcceptFiles(hwnd, true);
        let mut abd = appbar_data(hwnd);
        SHAppBarMessage(ABM_NEW, &mut abd);
    }
    refresh_at(index);
    reposition();
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    // After the window is on screen: DWM ignores a backdrop asked for before
    // it has anything to composite.
    if let Some((backdrop, radius)) = read_at(index, |s| (s.backdrop, s.look.corner_radius))
        && backdrop.on()
    {
        super::backdrop::apply(hwnd, backdrop, theme::is_dark_cached(), radius);
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, true);
        }
    }
    schedule_hide();
}

/// Takes one bar off the screen: its reserved space back, its window and
/// font gone.
fn discard(s: Strip) {
    unsafe {
        let mut abd = appbar_data(s.hwnd);
        SHAppBarMessage(ABM_REMOVE, &mut abd);
        let _ = DestroyWindow(s.hwnd);
        let _ = DeleteObject(HGDIOBJ(s.font.0));
    }
}

// ---------------------------------------------------------------- auto-hide

fn auto_hide_on_at(index: usize) -> bool {
    read_at(index, |s| s.look.auto_hide != AutoHide::Off).unwrap_or(false)
}

// ------------------------------------------- beside a hiding Windows taskbar
//
// Two bars auto-hiding on the same edge would fight over it: ours, topmost
// and with a line at the very edge, took every pointer meant for the Windows
// taskbar, which could then never be brought up. So when the Windows taskbar
// on a bar's monitor hides itself on the same edge, the bar keeps clear of
// the edge: it sits where the taskbar ends, appears when Windows brings the
// taskbar up, and goes again with it. Windows has no supported way to bring
// its hidden taskbar up, so it is always that way round.

/// Whether the Windows taskbar is set to hide itself (one setting for
/// every screen's).
fn taskbar_hides_itself() -> bool {
    let mut abd = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, ..Default::default() };
    let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut abd) } as u32;
    state & ABS_AUTOHIDE != 0
}

/// The Windows taskbar on the monitor at `mon`: its window, and where it is.
fn taskbar_on_screen(mon: RECT) -> Option<(HWND, autohide::Taskbar)> {
    for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut after: Option<HWND> = None;
        while let Ok(h) = unsafe { FindWindowExW(None, after, class, PCWSTR::null()) } {
            if let Some(tb) = taskbar_state(h, mon) {
                return Some((h, tb));
            }
            after = Some(h);
        }
    }
    None
}

/// Where taskbar window `h` is, read against the monitor at `mon`.
///
/// Windows 10 hides its taskbar by moving it past the edge. Windows 11
/// leaves it where it is and has DWM *cloak* it (still there, not drawn),
/// so a cloaked taskbar counts as hidden whatever its place says.
fn taskbar_state(h: HWND, mon: RECT) -> Option<autohide::Taskbar> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r) }.ok()?;
    let mut tb = autohide::taskbar_on(rect_tuple(r), rect_tuple(mon))?;
    let mut cloaked = 0u32;
    let read = unsafe {
        DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, std::mem::size_of::<u32>() as u32)
    };
    if read.is_ok() && cloaked != 0 {
        tb.shown = false;
    }
    Some(tb)
}

/// `r` with `by` pixels taken off its `edge` side.
fn inset(r: RECT, edge: Edge, by: i32) -> RECT {
    match edge {
        Edge::Bottom => RECT { bottom: r.bottom - by, ..r },
        Edge::Top => RECT { top: r.top + by, ..r },
        Edge::Left => RECT { left: r.left + by, ..r },
        Edge::Right => RECT { right: r.right - by, ..r },
    }
}

thread_local! {
    /// The hooks watching the taskbars move (Windows 10) and be cloaked or
    /// uncloaked (Windows 11), and Explorer's process they watch (a new
    /// Explorer is a new process, so new hooks).
    static TASKBAR_HOOK: Cell<Option<([HWINEVENTHOOK; 2], u32)>> = const { Cell::new(None) };
}

/// Watches the Windows taskbars move while any bar sits beside one, and
/// stops when none does. Called whenever a bar is placed.
fn watch_taskbars() {
    let taskbar = (0..count()).find_map(|i| read_at(i, |s| s.beside.map(|(t, _)| t)).flatten());
    let pid = taskbar.map(|t| {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(t, Some(&mut pid)) };
        pid
    });
    let current = TASKBAR_HOOK.with(|h| h.get());
    if current.map(|(_, p)| p) == pid {
        return;
    }
    if let Some((hooks, _)) = current {
        for hook in hooks {
            unsafe {
                let _ = UnhookWinEvent(hook);
            }
        }
    }
    let new = pid.filter(|&p| p != 0).and_then(|pid| {
        let hook =
            |from, to| unsafe { SetWinEventHook(from, to, None, Some(taskbar_event), pid, 0, WINEVENT_OUTOFCONTEXT) };
        let hooks = [
            hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
            hook(EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ];
        if hooks.iter().any(|h| h.is_invalid()) {
            for h in hooks.into_iter().filter(|h| !h.is_invalid()) {
                unsafe {
                    let _ = UnhookWinEvent(h);
                }
            }
            return None;
        }
        Some((hooks, pid))
    });
    TASKBAR_HOOK.with(|h| h.set(new));
}

/// Something in Explorer moved, or was cloaked or uncloaked. Arrives on this thread, through its message
/// loop (`WINEVENT_OUTOFCONTEXT`).
unsafe extern "system" fn taskbar_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if id_object == OBJID_WINDOW.0 {
        taskbar_moved(hwnd);
    }
}

/// A window moved: if it is a taskbar a bar sits beside, the bar comes up
/// with it, or goes once it has gone (after the usual delay, and not while
/// the bar is in use).
fn taskbar_moved(hwnd: HWND) {
    for_each(|i| {
        let Some((h, mon)) = read_at(i, |s| s.beside.filter(|(t, _)| *t == hwnd).map(|_| (s.hwnd, s.mon))).flatten()
        else {
            return;
        };
        let Some(tb) = taskbar_state(hwnd, mon) else { return };
        if tb.shown {
            reveal_at(i, h);
        } else {
            unsafe {
                let delay = read_at(i, |s| s.look.auto_hide_delay_ms).unwrap_or(600);
                SetTimer(Some(h), TIMER_HIDE_DELAY, delay.clamp(1, 3000), None);
            }
        }
    });
}

/// Brings one auto-hidden bar back.
fn reveal_at(index: usize, h: HWND) {
    unsafe {
        let _ = KillTimer(Some(h), TIMER_HIDE_DELAY);
    }
    let start = with_at(index, |s| std::mem::replace(&mut s.hide_target, 0.0) != 0.0 || s.hide > 0.0).unwrap_or(false);
    if start {
        with_at(index, |s| s.hide_last = std::time::Instant::now());
        unsafe {
            SetTimer(Some(h), TIMER_HIDE_ANIM, 10, None);
        }
    }
}

// ------------------------------------------------------- full-screen apps

/// Classes that cover a monitor without anything running full screen on it:
/// the desktop (and the window the wallpaper slideshow puts in front of it)
/// and the taskbar itself. Clicking the desktop makes `Progman` or `WorkerW`
/// the window in front, which would otherwise read as a frameless window
/// over the whole screen.
const SHELL_CLASSES: [&str; 4] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];

/// The window in front, as what a bar needs to decide whether to get out of
/// its way: where it is, and whether it still has a frame of its own.
///
/// `None` means there is nothing to hide from: no window in front, a
/// minimized one, one of our own (a flyout or the search window), or the
/// desktop and the shell's own bars.
fn front_window() -> Option<((i32, i32, i32, i32), bool)> {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == std::process::id() {
            return None;
        }
        let mut class = [0u16; 64];
        let len = GetClassNameW(h, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..len.min(class.len())]);
        if SHELL_CLASSES.contains(&class.as_str()) {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).ok()?;
        let style = GetWindowLongW(h, GWL_STYLE) as u32;
        let framed = style & (WS_CAPTION.0 | WS_THICKFRAME.0) != 0;
        Some(((r.left, r.top, r.right, r.bottom), framed))
    }
}

/// Looks for a full-screen app and takes each bar off the screen, or puts it
/// back, to match.
///
/// A bar gets out of the way of a game or a full-screen video whatever
/// *Auto-hide* is set to — but only for a window that really is full screen,
/// and only on the monitor that window covers. `ABN_FULLSCREENAPP`, the
/// shell's word for it, cannot be trusted for either:
///
/// - Windows 10 counts any window reaching every edge of a monitor, an
///   ordinary maximized one included, which happens as soon as nothing
///   reserves space on that edge — *Reserve space* turned off, an
///   auto-hiding bar, or a Windows taskbar set to hide itself.
/// - It goes to every app bar on every screen, so a game on one monitor
///   took the bars on the others with it.
/// - Its matching "back to normal" goes missing often enough — a game that
///   exits while another window has the focus, Explorer's own state getting
///   out of step — to leave a bar hidden for good, with *Auto-hide* set to
///   *Never* and no way back short of restarting the app.
///
/// So the claim is never taken on trust. The window in front is measured
/// against each bar's own monitor by [`autohide::full_screen_on`], each bar
/// decides for itself, and everything that changes which window is in front
/// checks again — as does a timer while a bar is hidden, so a notification
/// that never arrives costs at most a second.
pub fn fullscreen_check() {
    let front = front_window();
    for_each(|i| {
        let Some((h, mon, was)) = read_at(i, |s| (s.hwnd, rect_tuple(s.mon), s.full_screen)) else {
            return;
        };
        let now = front.is_some_and(|(win, framed)| autohide::full_screen_on(win, mon, framed));
        if now == was {
            return;
        }
        with_at(i, |s| s.full_screen = now);
        if now {
            flyout::close();
        }
        unsafe {
            let _ = ShowWindow(h, if now { SW_HIDE } else { SW_SHOWNOACTIVATE });
            if now {
                SetTimer(Some(h), TIMER_FULLSCREEN, FULLSCREEN_RECHECK_MS, None);
            } else {
                let _ = KillTimer(Some(h), TIMER_FULLSCREEN);
            }
        }
        if !now {
            // Back on screen where it belongs: the window was hidden, so
            // its last drawing has to be put on it again.
            reposition_at(i);
            present_frame_at(i);
        }
    });
}

fn rect_tuple(r: RECT) -> (i32, i32, i32, i32) {
    (r.left, r.top, r.right, r.bottom)
}

/// The pointer left the bar (or a flyout or menu closed): hide after the
/// delay, if auto-hide is on.
fn schedule_hide() {
    for_each(|i| {
        let Some((h, delay)) =
            read_at(i, |s| (s.look.auto_hide != AutoHide::Off).then_some((s.hwnd, s.look.auto_hide_delay_ms)))
                .flatten()
        else {
            return;
        };
        unsafe {
            SetTimer(Some(h), TIMER_HIDE_DELAY, delay.clamp(1, 3000), None);
        }
    });
}

/// Brings an auto-hidden bar back (the pointer reached it, or a flyout is
/// opening from the keyboard).
pub fn reveal() {
    let Some(h) = hwnd() else { return };
    unsafe {
        let _ = KillTimer(Some(h), TIMER_HIDE_DELAY);
    }
    if with(|s| std::mem::replace(&mut s.hide_target, 0.0) != 0.0 || s.hide > 0.0).unwrap_or(false) {
        start_hide_anim(h);
    }
}

fn start_hide_anim(h: HWND) {
    with(|s| s.hide_last = std::time::Instant::now());
    unsafe {
        SetTimer(Some(h), TIMER_HIDE_ANIM, 10, None);
    }
}

/// The hide delay ran out: hide unless the bar is still in use.
fn hide_now(h: HWND) {
    unsafe {
        let _ = KillTimer(Some(h), TIMER_HIDE_DELAY);
    }
    let busy = with(|s| s.menu_up || s.drag.is_some() || s.moving || s.press.is_some()).unwrap_or(true);
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    let over = with(|s| {
        let r = s.win;
        pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom
    })
    .unwrap_or(false);
    // Beside a hiding taskbar that is showing: they go together.
    let taskbar_up = read(|s| s.beside.map(|(t, _)| (t, s.mon)))
        .flatten()
        .is_some_and(|(t, mon)| taskbar_state(t, mon).is_some_and(|tb| tb.shown));
    if busy || over || taskbar_up || flyout::is_open() {
        schedule_hide();
        return;
    }
    with(|s| s.hide_target = 1.0);
    start_hide_anim(h);
}

/// A frame of hiding or showing.
fn hide_frame(h: HWND) {
    let done = with(|s| {
        let dt = s.hide_last.elapsed().as_secs_f32() * 1000.0;
        s.hide_last = std::time::Instant::now();
        s.hide = autohide::step(s.hide, s.hide_target, dt);
        s.hide == s.hide_target
    })
    .unwrap_or(true);
    present_frame();
    if done {
        unsafe {
            let _ = KillTimer(Some(h), TIMER_HIDE_ANIM);
        }
    }
}

/// Shows the last drawing where auto-hide has the bar right now.
fn present_frame() {
    present_frame_at(active());
}

/// Puts a bar's last drawing on screen.
///
/// Everything it needs is copied out of the list first and the borrow let go
/// before any of it is drawn. `UpdateLayeredWindow` and `SetWindowPos` both
/// send messages to windows on this thread and wait for them, so a window
/// proc runs *inside* those calls — and with a bar on each screen, putting one
/// on screen lands in the other one's proc, which asks the list for the bar it
/// belongs to. Holding the borrow across the call made that a panic, and the
/// app died on startup with the second monitor attached.
fn present_frame_at(index: usize) {
    let Some(what) = read_at(index, |s| {
        let across = if s.edge.vertical() { ui::rect_w(&s.win) } else { ui::rect_h(&s.win) };
        let reveal = scale(autohide::REVEAL_DIP, s.dpi);
        let ((dx, dy), alpha) = match s.beside {
            // Beside a hiding taskbar: slides into the taskbar's place, and
            // the window goes once there (see below), leaving the edge free.
            Some((_, gap)) => autohide::placement(s.look.auto_hide, s.hide, s.edge, gap, 0),
            None => autohide::placement(s.look.auto_hide, s.hide, s.edge, across, reveal),
        };
        let gone = s.beside.is_some() && s.hide >= 1.0;
        // The picture is shared, not copied: an `Rc` costs a counter, where
        // cloning the pixmap would cost the whole bar every frame.
        (s.frame.clone(), s.hwnd, s.win, s.backdrop, (dx, dy), alpha, (gone, s.full_screen))
    }) else {
        return;
    };
    let (frame, hwnd, win, backdrop, (dx, dy), alpha, (gone, full_screen)) = what;
    // Hidden beside a hiding taskbar, the window is off the screen entirely:
    // a line of it at the edge would sit on the taskbar's own. (A full-screen
    // app has it hidden anyway, and `fullscreen_check` brings it back.)
    if !full_screen {
        let visible = unsafe { IsWindowVisible(hwnd) }.as_bool();
        if visible == gone {
            unsafe {
                let _ = ShowWindow(hwnd, if gone { SW_HIDE } else { SW_SHOWNOACTIVATE });
            }
        }
    }
    let Some(pix) = frame else { return };
    {
        let s = Placed { hwnd, win, backdrop };
        if s.backdrop.on() {
            // A window with a backdrop isn't layered, so the picture can't be
            // moved or faded as it is put on screen: the window itself moves,
            // and `WM_PAINT` draws into it. Auto-hide is always Slide with a
            // backdrop (see `Appearance::over_backdrop`), so ignoring `alpha`
            // loses nothing.
            unsafe {
                let _ = SetWindowPos(
                    s.hwnd,
                    Some(HWND_TOPMOST),
                    s.win.left + dx,
                    s.win.top + dy,
                    ui::rect_w(&s.win),
                    ui::rect_h(&s.win),
                    SWP_NOACTIVATE,
                );
                let _ = InvalidateRect(Some(s.hwnd), None, false);
            }
        } else {
            canvas::present_pixmap_alpha(&pix, s.hwnd, s.win.left + dx, s.win.top + dy, alpha);
        }
    }
}

/// Where a bar is and how it is drawn, copied out of the list so it can be
/// used after the borrow has been let go.
struct Placed {
    hwnd: HWND,
    win: RECT,
    backdrop: Backdrop,
}

/// Draws the last picture into a bar that has a backdrop: an ordinary window,
/// painted like any other, with DWM's blur showing through wherever the
/// picture is clear.
fn on_paint(hwnd: HWND) {
    let Some(index) = index_of(hwnd) else { return };
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        // Black first: in a window whose frame is extended, that is the glass
        // DWM shows its backdrop through. Whatever the picture draws on top
        // hides the backdrop, which is exactly what the icons and text should
        // do; the bar's own background is left black on purpose, so what the
        // user sees behind the icons is the backdrop itself.
        let black = CreateSolidBrush(COLORREF(0));
        if !black.is_invalid() {
            FillRect(hdc, &ps.rcPaint, black);
            let _ = DeleteObject(HGDIOBJ(black.0));
        }
        // The picture comes out of the list before it is drawn, for the same
        // reason as in `present_frame_at`.
        let frame = read_at(index, |s| s.frame.clone()).flatten();
        if let Some(pix) = frame {
            canvas::paint_pixmap(&pix, hdc, 0, 0);
        }
        let _ = EndPaint(hwnd, &ps);
    }
}

/// Removes every bar, releasing the screen space they reserved.
pub fn destroy() {
    flyout::close();
    let taken: Vec<Strip> = STRIPS.with(|s| std::mem::take(&mut *s.borrow_mut()));
    for s in taken {
        discard(s);
    }
    ACTIVE.with(|a| a.set(0));
    watch_taskbars();
}

/// Explorer restarted: its AppBar list is gone, so register again.
pub fn shell_restarted() {
    for_each(|i| {
        if let Some(h) = read_at(i, |s| s.hwnd) {
            unsafe {
                let mut abd = appbar_data(h);
                SHAppBarMessage(ABM_NEW, &mut abd);
            }
            reposition_at(i);
        }
    });
    fullscreen_check();
}

pub fn theme_changed() {
    let (_, colors) = current_look();
    for_each(|i| {
        if with_at(i, |s| s.colors = colors).is_some() {
            render();
        }
    });
    flyout::close();
}

/// An icon was replaced (custom icon picked or reset).
pub fn icon_changed(key: &str) {
    for_each(|i| {
        with_at(i, |s| s.icons.remove(key));
    });
    flyout::icon_changed(key);
    refresh();
}

// ---------------------------------------------------------------- items & layout

/// Rebuilds the buttons from the configuration (root categories, then pinned
/// apps that still exist).
pub fn refresh() {
    for_each(refresh_at);
    flyout::refresh();
}

/// Rebuilds one bar's buttons. Each bar loads its own icons: monitors can
/// differ in DPI, and the icons are drawn at that bar's size.
fn refresh_at(index: usize) {
    if read_at(index, |_| ()).is_none() {
        return;
    }
    let (items, names, sources) = app::with(|s| {
        let mut items = Vec::new();
        let mut names = Vec::new();
        for key in s.cfg.bar_keys() {
            if let Some(id) = key.strip_prefix("cat:").and_then(|id| id.parse::<u64>().ok()) {
                if let Some(c) = s.cfg.categories.iter().find(|c| c.id == id) {
                    items.push(Item::Category(id));
                    names.push(c.name.clone());
                }
            } else if let Some(a) = s.catalog.get(&key) {
                items.push(Item::App(key));
                names.push(a.name.clone());
            }
        }
        let sources: Vec<_> = items.iter().map(|it| (key_of(it), app::icon_source_for(s, &key_of(it)))).collect();
        (items, names, sources)
    });
    let (size, missing) = with_at(index, |st| {
        // Loaded larger than shown, so magnified icons stay sharp.
        let size = scale(st.look.icon_size as i32 * 3 / 2, st.dpi);
        let missing: Vec<_> = sources.into_iter().filter(|(k, _)| !st.icons.contains_key(k)).collect();
        (size, missing)
    })
    .unwrap_or_default();
    // A handful of icons, from Windows' own icon cache.
    let loaded: Vec<_> =
        missing.into_iter().map(|(k, src)| (k, src.and_then(|src| canvas::icon_pixmap(&src, size)))).collect();
    with_at(index, |st| {
        st.icons.extend(loaded);
        st.items = items;
        st.names = names;
    });
    relayout_at(index);
}

pub fn key_of(item: &Item) -> String {
    match item {
        Item::Category(id) => format!("cat:{id}"),
        Item::App(id) => id.clone(),
    }
}

fn empty_metrics() -> Metrics {
    Metrics { pad: 0, item_w: 1, gap: 0, left: Vec::new(), right: Vec::new() }
}

fn metrics(s: &Strip) -> Metrics {
    let d = s.dpi;
    let (all, link) = if s.edge.vertical() {
        // Upright: each button is a square-ish cell; Link shows just its glyph.
        (scale(32, d), scale(36, d))
    } else {
        (
            if s.look.all_icon.is_some() {
                scale(s.look.icon_size as i32 + 14, d)
            } else {
                canvas::measure("All", s.font).0 + scale(20, d)
            },
            scale(16 + 6, d) + canvas::measure("Link", s.font).0 + scale(20, d),
        )
    };
    let settings = scale(36, d);
    Metrics {
        pad: scale(8, d),
        item_w: scale(s.look.icon_size as i32 + 14, d),
        gap: scale(4, d),
        left: vec![all],
        right: vec![link, settings],
    }
}

/// Margin around the bar inside the window, in pixels.
fn margin(s: &Strip) -> i32 {
    scale(s.look.margin as i32, s.dpi)
}

/// The bar's thickness across its length (its height, or its width when it
/// stands on a side edge), in pixels.
fn thickness(s: &Strip) -> i32 {
    (if s.edge.vertical() { ui::rect_w(&s.win) } else { ui::rect_h(&s.win) }) - 2 * margin(s)
}

/// The bar's length, along which its buttons run.
fn length(s: &Strip) -> i32 {
    (if s.edge.vertical() { ui::rect_h(&s.win) } else { ui::rect_w(&s.win) }) - 2 * margin(s)
}

/// A client-area point's position along the bar, and across it.
fn along(s: &Strip, x: i32, y: i32) -> i32 {
    if s.edge.vertical() { y } else { x }
}

fn across(s: &Strip, x: i32, y: i32) -> i32 {
    if s.edge.vertical() { x } else { y }
}

/// Client rectangle of a slot, the bar's full thickness.
fn slot_rect(s: &Strip, slot: Slot) -> RECT {
    let (m, t) = (margin(s), thickness(s));
    if s.edge.vertical() {
        RECT { left: m, top: m + slot.x, right: m + t, bottom: m + slot.right() }
    } else {
        RECT { left: m + slot.x, top: m, right: m + slot.right(), bottom: m + t }
    }
}

fn relayout_at(index: usize) {
    let Some(h) = read_at(index, |s| s.hwnd) else { return };
    let tools = with_at(index, |s| {
        let len = length(s);
        s.layout = striplayout::bar_layout(len, &metrics(s), s.items.len(), s.look.dock_width == DockWidth::Fit);
        let mut tools: Vec<(String, Slot)> = vec![
            ("All apps".into(), s.layout.left[LEFT_ALL]),
            ("Add an app, file, website or web app".into(), s.layout.right[RIGHT_LINK]),
            ("Settings".into(), s.layout.right[RIGHT_SETTINGS]),
        ];
        // Categories open on hover, so only apps get a name tooltip.
        for (i, slot) in s.layout.items.iter().enumerate() {
            if matches!(s.items[i], Item::App(_)) {
                tools.push((s.names[i].clone(), *slot));
            }
        }
        let tools: Vec<(String, RECT)> = tools.into_iter().map(|(n, slot)| (n, slot_rect(s, slot))).collect();
        (s.tooltip, std::mem::replace(&mut s.tools, tools.len()), tools)
    });
    if let Some((tooltip, old_count, tools)) = tools {
        ui::set_tools(tooltip, h, old_count, &tools);
    }
    render_at(index);
}

/// The button under a client-area point.
fn hit_at(x: i32, y: i32) -> Option<Hit> {
    read(|s| {
        let m = margin(s);
        let a = across(s, x, y);
        if a < m || a >= m + thickness(s) {
            return None;
        }
        striplayout::hit(&s.layout, along(s, x, y) - m)
    })
    .flatten()
}

fn slot_of(s: &Strip, hit: Hit) -> Option<Slot> {
    match hit {
        Hit::Left(i) => s.layout.left.get(i).copied(),
        Hit::Item(i) => s.layout.items.get(i).copied(),
        Hit::Right(i) => s.layout.right.get(i).copied(),
    }
}

/// Screen rectangle of a button (flyouts open from it).
pub fn button_rect(hit: Hit) -> Option<RECT> {
    read(|s| {
        let rc = slot_rect(s, slot_of(s, hit)?);
        Some(RECT {
            left: s.win.left + rc.left,
            top: s.win.top + rc.top,
            right: s.win.left + rc.right,
            bottom: s.win.top + rc.bottom,
        })
    })
    .flatten()
}

/// The strip's DPI (96 if it isn't shown).
pub fn dpi() -> u32 {
    with(|s| s.dpi).unwrap_or(96)
}

/// How deep categories may nest so every level of flyouts fits, given where
/// the bar is (see `striplayout::max_levels`). With bars on several screens
/// the smallest answer wins, so the limit holds on every one of them.
pub fn max_levels() -> usize {
    let height = app::with(|s| s.cfg.settings.strip_height);
    let bars: Vec<(Edge, u32, RECT)> = STRIPS.with(|s| s.borrow().iter().map(|st| (st.edge, st.dpi, st.mon)).collect());
    let levels = |(edge, dpi, mon): (Edge, u32, RECT)| {
        let bar = scale(height.clamp(24, 96) as i32, dpi);
        striplayout::max_levels(edge, (ui::rect_w(&mon), ui::rect_h(&mon)), bar, dpi)
    };
    match bars.into_iter().map(levels).min() {
        Some(n) => n,
        // No bar yet: answer for one on the main screen, as the settings ask.
        None => {
            let setting = app::with(|s| s.cfg.settings.strip_edge);
            levels((setting.resolve(Edge::Bottom), 96, primary_monitor().0))
        }
    }
}

/// The *All* button.
pub fn all_button() -> Hit {
    Hit::Left(LEFT_ALL)
}

/// What a bar button's flyout shows.
#[derive(Clone, PartialEq)]
pub enum Opens {
    All,
    Category(u64),
    /// A pinned folder.
    Folder(std::path::PathBuf),
}

/// What `item` opens as a flyout, if anything (categories, and apps that
/// are folders).
fn opens_of(item: &Item) -> Option<Opens> {
    match item {
        Item::Category(id) => Some(Opens::Category(*id)),
        Item::App(id) => app::folder_of(id).map(Opens::Folder),
    }
}

/// Opens the flyout of a bar button.
fn open_flyout(opens: Opens, hit: Hit) {
    match opens {
        Opens::All => flyout::toggle_all(hit),
        Opens::Category(id) => flyout::open_category(id, hit),
        Opens::Folder(path) => flyout::open_folder(path, hit),
    }
}

/// The buttons that open a flyout, in bar order: *All*, then each category
/// and pinned folder.
pub fn flyout_buttons() -> Vec<(Hit, Opens)> {
    let items: Vec<Item> = read(|s| s.items.clone()).unwrap_or_default();
    let mut v = vec![(all_button(), Opens::All)];
    for (i, item) in items.iter().enumerate() {
        if let Some(o) = opens_of(item) {
            v.push((Hit::Item(i), o));
        }
    }
    v
}

/// The edge the strip is docked against (flyouts open away from it).
pub fn edge() -> Edge {
    with(|s| s.edge).unwrap_or(Edge::Bottom)
}

pub fn item(hit: Hit) -> Option<Item> {
    match hit {
        Hit::Item(i) => read(|s| s.items.get(i).cloned()).flatten(),
        _ => None,
    }
}

/// The flyout tells the strip which button it hangs from (drawn pressed).
pub fn set_open(hit: Option<Hit>) {
    if with(|s| std::mem::replace(&mut s.open, hit) != hit).unwrap_or(false) {
        render();
    }
    if hit.is_none() {
        // The flyouts closed: an auto-hiding bar may go now.
        schedule_hide();
    }
}

/// Whether the pointer is over a given button.
pub fn pointer_over(hit: Hit) -> bool {
    let Some(rc) = button_rect(hit) else { return false };
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    pt.x >= rc.left && pt.x < rc.right && pt.y >= rc.top && pt.y < rc.bottom
}

// ---------------------------------------------------------------- screen readers

/// The bar's buttons in the order screen readers walk them.
fn accessible_hits(s: &Strip) -> Vec<Hit> {
    let mut v = vec![Hit::Left(LEFT_ALL)];
    v.extend((0..s.layout.items.len()).map(Hit::Item));
    v.extend([Hit::Right(RIGHT_LINK), Hit::Right(RIGHT_SETTINGS)]);
    v
}

/// The bar as screen readers see it: a toolbar of buttons.
pub fn accessible() -> super::access::Tree {
    use windows::Win32::UI::Accessibility::{
        ROLE_SYSTEM_BUTTONMENU, ROLE_SYSTEM_PUSHBUTTON, ROLE_SYSTEM_TOOLBAR, STATE_SYSTEM_HASPOPUP,
    };
    use windows::Win32::UI::WindowsAndMessaging::{STATE_SYSTEM_EXPANDED, STATE_SYSTEM_HOTTRACKED};
    // Asked while the bars are being changed: nothing to say this moment.
    let children = try_read(|s| {
        accessible_hits(s)
            .into_iter()
            .filter_map(|hit| {
                let rc = slot_rect(s, slot_of(s, hit)?);
                let (name, popup, description) = match hit {
                    Hit::Left(_) => ("All apps".to_string(), true, String::new()),
                    Hit::Item(i) => match s.items.get(i)? {
                        Item::Category(_) => (s.names[i].clone(), true, "Category".to_string()),
                        Item::App(id) => {
                            let folder = app::try_with(|s| s.catalog.get(id).is_some_and(|a| a.folder.is_some()))
                                .unwrap_or(false);
                            let running = super::running::is_running(id);
                            let what = if folder {
                                "Folder"
                            } else if running {
                                "Running"
                            } else {
                                ""
                            };
                            (s.names[i].clone(), folder, what.to_string())
                        }
                    },
                    Hit::Right(RIGHT_LINK) => {
                        ("Link: add an app, file, website or web app".into(), false, String::new())
                    }
                    Hit::Right(_) => ("Settings".into(), false, String::new()),
                };
                let mut state = 0;
                if popup {
                    state |= STATE_SYSTEM_HASPOPUP;
                }
                if s.open == Some(hit) {
                    state |= STATE_SYSTEM_EXPANDED;
                }
                if s.hover == Some(hit) {
                    state |= STATE_SYSTEM_HOTTRACKED;
                }
                Some(super::access::Element {
                    name,
                    role: if popup { ROLE_SYSTEM_BUTTONMENU } else { ROLE_SYSTEM_PUSHBUTTON },
                    state,
                    rect: RECT {
                        left: s.win.left + rc.left,
                        top: s.win.top + rc.top,
                        right: s.win.left + rc.right,
                        bottom: s.win.top + rc.bottom,
                    },
                    action: "Open",
                    description,
                })
            })
            .collect()
    })
    .unwrap_or_default();
    super::access::Tree { name: "FlexTaskbar".into(), role: ROLE_SYSTEM_TOOLBAR, children }
}

// ---------------------------------------------------------------- docking

fn appbar_data(hwnd: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uCallbackMessage: WM_APP_APPBAR,
        ..Default::default()
    }
}

/// (monitor rect, work area) of the primary monitor.
fn primary_monitor() -> (RECT, RECT) {
    unsafe {
        let mon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut mi);
        (mi.rcMonitor, mi.rcWork)
    }
}

fn abe(edge: Edge) -> u32 {
    match edge {
        Edge::Bottom => ABE_BOTTOM,
        Edge::Top => ABE_TOP,
        Edge::Left => ABE_LEFT,
        Edge::Right => ABE_RIGHT,
    }
}

/// `rect` cut down to a band `thickness` deep along `edge`.
fn band(rect: RECT, edge: Edge, thickness: i32) -> RECT {
    match edge {
        Edge::Bottom => RECT { top: rect.bottom - thickness, ..rect },
        Edge::Top => RECT { bottom: rect.top + thickness, ..rect },
        Edge::Left => RECT { right: rect.left + thickness, ..rect },
        Edge::Right => RECT { left: rect.right - thickness, ..rect },
    }
}

/// The Windows taskbar's edge of the primary monitor.
fn taskbar_edge(h: HWND) -> Edge {
    let mut tb = appbar_data(h);
    let edge = unsafe { if SHAppBarMessage(ABM_GETTASKBARPOS, &mut tb) != 0 { tb.uEdge } else { ABE_BOTTOM } };
    match edge {
        ABE_TOP => Edge::Top,
        ABE_LEFT => Edge::Left,
        ABE_RIGHT => Edge::Right,
        _ => Edge::Bottom,
    }
}

/// Docks the active bar against its edge of its own monitor. The monitor it
/// sits on is looked up afresh, so a screen that moved or changed resolution
/// is followed; a screen that went away leaves the bar where it was until
/// `apply_settings` removes it.
fn reposition() {
    reposition_at(active());
}

/// Docks one bar against its edge of its own monitor.
///
/// Everything here names the bar by index rather than working on "the active
/// one". The AppBar messages below send messages to other windows on this
/// thread and wait for them, so a window proc runs inside them — and a proc
/// makes its own bar the active one. Reading the active bar after that point
/// would be reading a different bar, and writing to it would put this bar's
/// place and size on another screen's.
fn reposition_at(index: usize) {
    let Some((h, device)) = read_at(index, |s| (s.hwnd, s.device.clone())) else { return };
    if REPOSITIONING.with(|r| r.replace(true)) {
        return; // our own ABM_SETPOS can notify us again
    }
    let (size_dip, reserve, setting) = app::with(|s| {
        (s.cfg.settings.strip_height.clamp(24, 96), s.cfg.settings.reserve_space, s.cfg.settings.strip_edge)
    });
    let dpi = ui::dpi_of(h);
    let margin_dip = read_at(index, |s| s.look.margin).unwrap_or(0) as i32;
    // The window is the bar plus its floating margin on every side.
    let thickness = scale(size_dip as i32, dpi) + 2 * scale(margin_dip, dpi);
    let (monitor, work) = match super::monitors::all().into_iter().find(|s| s.device == device) {
        Some(screen) => (super::monitors::to_rect(screen.bounds), super::monitors::to_rect(screen.work)),
        None => read_at(index, |s| (s.mon, s.work)).unwrap_or_else(primary_monitor),
    };
    with_at(index, |s| {
        s.mon = monitor;
        s.work = work;
    });
    let mut abd = appbar_data(h);
    let edge = setting.resolve(taskbar_edge(h));
    let beside = if auto_hide_on_at(index) && taskbar_hides_itself() {
        match taskbar_on_screen(monitor) {
            Some((t, tb)) => (tb.edge == edge).then_some((t, tb.thickness)),
            // Part-way through showing or hiding, the taskbar's window can be
            // where no edge accounts for it: keep to the last reading.
            None => read_at(index, |s| s.beside).flatten().filter(|(t, _)| unsafe { IsWindow(Some(*t)) }.as_bool()),
        }
    } else {
        None
    };
    with_at(index, |s| s.beside = beside);

    // An auto-hiding bar doesn't keep screen space: windows go under it.
    let reserve = reserve && !auto_hide_on_at(index);
    let was_reserved = with_at(index, |s| std::mem::replace(&mut s.reserved, reserve)).unwrap_or(false);
    let rect = if reserve {
        abd.uEdge = abe(edge);
        abd.rc = band(monitor, edge, thickness);
        unsafe {
            SHAppBarMessage(ABM_QUERYPOS, &mut abd);
            // QUERYPOS moved the proposed edge past other bars; restore our size.
            abd.rc = band(abd.rc, edge, thickness);
            SHAppBarMessage(ABM_SETPOS, &mut abd);
        }
        abd.rc
    } else {
        if was_reserved {
            // Give the reserved space back: re-register without a position.
            unsafe {
                SHAppBarMessage(ABM_REMOVE, &mut abd);
                SHAppBarMessage(ABM_NEW, &mut abd);
            }
        }
        let work = if was_reserved {
            // The space just handed back isn't in `work` yet: ask again.
            super::monitors::all()
                .into_iter()
                .find(|s| s.device == device)
                .map(|s| super::monitors::to_rect(s.work))
                .unwrap_or(work)
        } else {
            work
        };
        // Auto-hiding: at the screen's own edge (over the Windows taskbar
        // while shown), so hiding leaves just a line at the very edge —
        // unless that taskbar hides itself too: then just inside it.
        match beside {
            Some((_, gap)) => band(inset(monitor, edge, gap), edge, thickness),
            None => band(if auto_hide_on_at(index) { monitor } else { work }, edge, thickness),
        }
    };
    let dpi_changed = with_at(index, |s| {
        s.edge = edge;
        s.win = rect;
        let changed = std::mem::replace(&mut s.dpi, dpi) != dpi;
        if changed {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(s.font.0));
            }
            s.font = canvas::font(scale(13, dpi), false);
            s.icons.clear();
        }
        changed
    })
    .unwrap_or(false);
    unsafe {
        let _ = SetWindowPos(
            h,
            Some(HWND_TOPMOST),
            rect.left,
            rect.top,
            ui::rect_w(&rect),
            ui::rect_h(&rect),
            SWP_NOACTIVATE,
        );
    }
    REPOSITIONING.with(|r| r.set(false));
    watch_taskbars();
    let icons_missing = read_at(index, |s| s.icons.is_empty() && !s.items.is_empty()).unwrap_or(false);
    if dpi_changed || icons_missing {
        refresh_at(index);
        flyout::refresh();
    } else {
        relayout_at(index);
    }
}

// ---------------------------------------------------------------- dragging

/// Which item each visible slot shows: the bar's order, or while dragging,
/// the order it would have if dropped now.
fn display_order(s: &Strip) -> Vec<usize> {
    let mut order: Vec<usize> = (0..s.items.len()).collect();
    if let Some((from, pos)) = s.drag {
        order.remove(from);
        order.insert(striplayout::drop_index(&s.layout.items, pos - margin(s)).min(order.len()), from);
    }
    order
}

/// Finishes a drag: the item moves to where it was dropped. Dropping it away
/// from the bar cancels.
fn drop_item(from: usize, x: i32, y: i32) {
    let target = with(|s| {
        let m = margin(s);
        let t = thickness(s);
        let a = across(s, x, y);
        let over_bar = a >= -t && a < 2 * m + 2 * t;
        let key = s.items.get(from).map(key_of)?;
        over_bar.then(|| (key, striplayout::drop_index(&s.layout.items, along(s, x, y) - m)))
    })
    .flatten();
    match target {
        Some((key, to)) if app::with(|s| s.cfg.move_bar_item(&key, to)) => {
            app::save();
        }
        _ => render(),
    }
}

/// Where an app dragged out of a flyout to the screen point `pt` would go,
/// if `pt` is on the bar's buttons.
fn incoming_at(s: &Strip, pt: POINT) -> Option<striplayout::DropOn> {
    let (x, y) = (pt.x - s.win.left, pt.y - s.win.top);
    let m = margin(s);
    let a = across(s, x, y);
    if a < m || a >= m + thickness(s) {
        return None;
    }
    let along = along(s, x, y) - m;
    let bar = s.layout.bar;
    // Not on All, Link or settings.
    let lo = s.layout.left.last().map_or(bar.x, |l| l.right());
    let hi = s.layout.right.first().map_or(bar.right(), |r| r.x);
    if along < lo || along >= hi {
        return None;
    }
    let is_category = |i: usize| matches!(s.items.get(i), Some(Item::Category(_)));
    match striplayout::drop_on(&s.layout.items, is_category, along) {
        // A smart category fills itself: nothing can be dropped in it.
        striplayout::DropOn::Into(i) if matches!(s.items.get(i), Some(Item::Category(id)) if app::is_smart(*id)) => {
            None
        }
        on => Some(on),
    }
}

/// An app is being dragged out of a flyout, the pointer now at `pt` (`None`
/// when it ended): show where it would land. Returns whether it would land
/// somewhere.
pub fn app_drag_over(pt: Option<POINT>) -> bool {
    let changed = with(|s| {
        let target = pt.and_then(|pt| incoming_at(s, pt));
        let changed = s.incoming != target;
        s.incoming = target;
        (changed, target.is_some())
    });
    let Some((changed, over)) = changed else { return false };
    if changed {
        render();
    }
    over
}

/// An app dragged out of a flyout was dropped at `pt`: filed in the
/// category under it, or pinned there. Returns whether it landed.
pub fn app_drop(pt: POINT, app_id: &str) -> bool {
    enum Landing {
        File(u64),
        /// In front of this button (`None`: at the end).
        Pin(Option<String>),
    }
    let landing = with(|s| {
        let target = incoming_at(s, pt);
        s.incoming = None;
        match target? {
            striplayout::DropOn::Into(i) => match s.items.get(i)? {
                Item::Category(id) => Some(Landing::File(*id)),
                Item::App(_) => None,
            },
            striplayout::DropOn::Before(i) => Some(Landing::Pin(s.items.get(i).map(key_of))),
        }
    })
    .flatten();
    let landed = match landing {
        Some(Landing::File(id)) => {
            app::with(|s| crate::tree::add_app(&mut s.cfg.categories, id, app_id));
            true
        }
        Some(Landing::Pin(before)) => {
            app::with(|s| {
                // The bar's own order counts buttons it can't show too.
                let keys = s.cfg.bar_keys();
                let index = before.and_then(|k| keys.iter().position(|b| *b == k)).unwrap_or(keys.len());
                s.cfg.pin_at(app_id, index);
            });
            true
        }
        None => false,
    };
    if landed {
        app::save();
    } else {
        render();
    }
    landed
}

/// While the bar itself is dragged: dock it against the edge nearest the
/// pointer (as the Windows taskbar does). Saved when the button is released.
fn move_bar() {
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    let mon = read(|s| s.mon).unwrap_or_else(|| primary_monitor().0);
    let edge = striplayout::edge_for_point((mon.left, mon.top, mon.right, mon.bottom), pt.x, pt.y);
    if with(|s| s.edge != edge).unwrap_or(false) {
        flyout::close();
        // One edge setting for every bar, so they all move together.
        app::with(|s| s.cfg.settings.strip_edge = crate::config::StripEdge::fixed(edge));
        for_each(reposition_at);
    }
}

// ---------------------------------------------------------------- hover animation

/// Where each visible icon's animation is heading.
fn anim_targets(s: &Strip) -> Vec<f32> {
    let m = margin(s);
    match s.look.hover_animation {
        HoverAnim::Magnify => {
            let centres: Vec<f32> = s.layout.items.iter().map(|sl| (sl.x + sl.w / 2) as f32).collect();
            let reach = s.layout.items.first().map(|sl| sl.w as f32 * 2.5).unwrap_or(0.0);
            anim::magnify_targets(&centres, s.anim_pointer.map(|p| (p - m) as f32), reach)
        }
        HoverAnim::Lift => {
            let hovered = match s.hover {
                Some(Hit::Item(i)) => Some(i),
                _ => None,
            };
            (0..s.layout.items.len()).map(|i| if hovered == Some(i) { 1.0 } else { 0.0 }).collect()
        }
        _ => vec![0.0; s.layout.items.len()],
    }
}

/// Advances the animation one frame. Returns whether it is still moving.
fn anim_step() -> bool {
    with(|s| {
        let now = std::time::Instant::now();
        let dt = (now - std::mem::replace(&mut s.anim_last, now)).as_secs_f32() * 1000.0;
        let targets = anim_targets(s);
        s.anim_levels.resize(targets.len(), 0.0);
        for (l, t) in s.anim_levels.iter_mut().zip(&targets) {
            *l = anim::approach(*l, *t, dt.min(100.0));
        }
        let since = s.anim_enter.map(|(_, t)| t.elapsed().as_secs_f32() * 1000.0);
        anim::busy(s.look.hover_animation, &s.anim_levels, &targets, since)
    })
    .unwrap_or(false)
}

/// The pointer moved on the strip (`None`: it left): start animating.
fn anim_pointer(hwnd: HWND, pos: Option<i32>, entered: Option<usize>) {
    let animate = with(|s| {
        if s.look.hover_animation == HoverAnim::Off {
            return false;
        }
        s.anim_pointer = pos;
        if let Some(i) = entered {
            s.anim_enter = Some((i, std::time::Instant::now()));
        }
        true
    })
    .unwrap_or(false);
    let start = animate
        && with(|s| {
            let start = !s.anim_running;
            if start {
                s.anim_running = true;
                s.anim_last = std::time::Instant::now();
            }
            start
        })
        .unwrap_or(false);
    if start {
        unsafe {
            SetTimer(Some(hwnd), TIMER_ANIM, 16, None);
        }
    }
}

// ---------------------------------------------------------------- drawing

fn render() {
    render_at(active());
}

fn render_at(index: usize) {
    let started = std::time::Instant::now();
    let drawn = read_at(index, |s| {
        let (w, h) = (ui::rect_w(&s.win), ui::rect_h(&s.win));
        let mut cv = Canvas::new(w, h)?;
        let d = s.dpi;
        let c = &s.colors;
        let vertical = s.edge.vertical();
        let m = margin(s) as f32;
        let bar = slot_rect(s, s.layout.bar);
        let rf = |rc: &RECT| (rc.left as f32, rc.top as f32, ui::rect_w(rc) as f32, ui::rect_h(rc) as f32);
        let radius = scale(s.look.corner_radius as i32, d) as f32;
        let border = if s.look.border_width > 0 { (scale(s.look.border_width as i32, d) as f32).max(1.0) } else { 0.0 };

        let (bx, by, bw, bh) = rf(&bar);
        cv.fill_round_rect(bx, by, bw, bh, radius, c.background);
        let docked_flush = radius == 0.0 && m == 0.0 && s.look.dock_width == DockWidth::Full;
        if border > 0.0 {
            if docked_flush {
                // Like the Windows taskbar: just a line on the side facing the desktop.
                match s.edge {
                    Edge::Bottom => cv.fill_round_rect(bx, by, bw, border, 0.0, c.border),
                    Edge::Top => cv.fill_round_rect(bx, by + bh - border, bw, border, 0.0, c.border),
                    Edge::Left => cv.fill_round_rect(bx + bw - border, by, border, bh, 0.0, c.border),
                    Edge::Right => cv.fill_round_rect(bx, by, border, bh, 0.0, c.border),
                }
            } else {
                cv.stroke_round_rect(bx, by, bw, bh, radius, border, c.border);
            }
        }

        let inset = scale(5, d) as f32;
        let r4 = scale(4, d) as f32;
        // A button's highlight: the slot, inset across the bar.
        let cell = |rc: &RECT| {
            let (x, y, w, h) = rf(rc);
            if vertical { (x + inset, y, w - 2.0 * inset, h) } else { (x, y + inset, w, h - 2.0 * inset) }
        };
        let draw_state = |cv: &mut Canvas, hit: Hit, slot: Slot| {
            let open = s.open == Some(hit);
            let hover = s.hover == Some(hit);
            let rc = slot_rect(s, slot);
            if open || hover {
                let fill = if open { c.pressed } else { c.hover };
                let (x, y, w, h) = cell(&rc);
                cv.fill_round_rect(x, y, w, h, r4, fill);
            }
            if open {
                // Accent pill on the screen-edge side of the button whose flyout is open.
                let long = scale(16, d) as f32;
                let short = scale(3, d) as f32;
                let (x, y, w, h) = cell(&rc);
                let (px, py, pw, ph) = match s.edge {
                    Edge::Bottom => (x + (w - long) / 2.0, y + h - short / 2.0, long, short),
                    Edge::Top => (x + (w - long) / 2.0, y - short / 2.0, long, short),
                    Edge::Left => (x - short / 2.0, y + (h - long) / 2.0, short, long),
                    Edge::Right => (x + w - short / 2.0, y + (h - long) / 2.0, short, long),
                };
                cv.fill_round_rect(px, py, pw, ph, short / 2.0, c.accent);
            }
        };
        let centre = |rc: &RECT| ((rc.left + rc.right) as f32 / 2.0, (rc.top + rc.bottom) as f32 / 2.0);

        // Start: All.
        let all = s.layout.left[LEFT_ALL];
        draw_state(&mut cv, Hit::Left(LEFT_ALL), all);
        let all_rc = slot_rect(s, all);
        // The user's picture instead of the word, if one was chosen.
        let all_size = scale(s.look.icon_size as i32, d).min(ui::rect_w(&all_rc)).min(ui::rect_h(&all_rc));
        let (cx, cy) = centre(&all_rc);
        let (ax, ay) = (cx as i32 - all_size / 2, cy as i32 - all_size / 2);
        let drawn = s
            .look
            .all_icon
            .as_deref()
            .and_then(|f| super::indicator::with_image(f, all_size, |img| cv.image(img, ax, ay, all_size, 1.0)));
        if drawn.is_none() {
            cv.text("All", all_rc, s.font, c.text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }

        // Centre: categories and pinned apps.
        let size = scale(s.look.icon_size as i32, d);
        // While dragging, the others make room where the dragged one would land.
        let order = display_order(s);
        // Hover animation: how much an icon may grow and rise in the bar.
        let max_scale = ((thickness(s) - scale(4, d)) as f32 / size as f32).min(1.5);
        let lift_room = ((thickness(s) - size) as f32 / 2.0 - scale(2, d) as f32).max(0.0);
        let (odx, ody) = s.edge.opening();
        let effect_of = |pos: usize| {
            if s.drag.is_some() {
                return anim::REST;
            }
            let since = s.anim_enter.filter(|(p, _)| *p == pos).map(|(_, t)| t.elapsed().as_secs_f32() * 1000.0);
            anim::effect(s.look.hover_animation, s.anim_levels.get(pos).copied().unwrap_or(0.0), since, max_scale)
        };
        let draw_item = |cv: &mut Canvas, i: usize, rc: RECT, fx: anim::Effect| {
            let (cx, cy) = centre(&rc);
            let (cx, cy) = (cx + odx * fx.lift * lift_room, cy + ody * fx.lift * lift_room);
            let size = (size as f32 * fx.scale).round() as i32;
            let x = (cx - size as f32 / 2.0) as i32;
            let y = (cy - size as f32 / 2.0) as i32;
            let is_cat = matches!(s.items[i], Item::Category(_));
            // A pinned folder opens a flyout too, so it gets the same mark.
            let opens_flyout = match &s.items[i] {
                Item::Category(_) => true,
                Item::App(id) => app::folder_of(id).is_some(),
            };
            match s.icons.get(&key_of(&s.items[i])).and_then(|p| p.as_ref()) {
                Some(img) => cv.image(img, x, y, size, 1.0),
                None if is_cat => cv.folder(x as f32, y as f32, size as f32, c.accent),
                None => {
                    let letter: String =
                        s.names[i].chars().next().map(|ch| ch.to_uppercase().collect()).unwrap_or_default();
                    let rc = RECT { left: x, top: y, right: x + size, bottom: y + size };
                    cv.text(&letter, rc, s.font, c.text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                }
            }
            if opens_flyout {
                // The "opens a flyout" mark (see `indicator`).
                super::indicator::draw(cv, &s.look, c, s.edge, x, y, size);
            }
            if let Item::App(id) = &s.items[i]
                && super::running::is_running(id)
            {
                let (x, y, w, h) = cell(&rc);
                let cell_rc = RECT { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 };
                super::indicator::running(cv, &s.look, c, s.edge, cell_rc, d);
            }
        };
        for (pos, slot) in s.layout.items.iter().enumerate() {
            let i = order[pos];
            let rc = slot_rect(s, *slot);
            if s.drag.is_some_and(|(from, _)| from == i) {
                // The drop spot.
                let (x, y, w, h) = cell(&rc);
                cv.fill_round_rect(x, y, w, h, r4, c.hover);
                continue;
            }
            if s.drag.is_none() {
                draw_state(&mut cv, Hit::Item(pos), *slot);
            }
            draw_item(&mut cv, i, rc, effect_of(pos));
        }
        // An app dragged in from a flyout: the category it would be filed in,
        // or a line where it would be pinned.
        match s.incoming {
            Some(striplayout::DropOn::Into(pos)) => {
                if let Some(slot) = s.layout.items.get(pos) {
                    let (x, y, w, h) = cell(&slot_rect(s, *slot));
                    cv.stroke_round_rect(x, y, w, h, r4, scale(2, d) as f32, c.accent);
                }
            }
            Some(striplayout::DropOn::Before(pos)) => {
                let gap = scale(4, d);
                let at = match (s.layout.items.get(pos), s.layout.items.last()) {
                    (Some(slot), _) => slot.x - gap / 2,
                    (None, Some(last)) => last.right() + gap / 2,
                    (None, None) => s.layout.bar.x + s.layout.bar.w / 2,
                };
                let w = scale(3, d);
                let (x, y, cw, ch) = cell(&slot_rect(s, Slot { x: at - w / 2, w }));
                cv.fill_round_rect(x, y, cw, ch, w as f32 / 2.0, c.accent);
            }
            None => {}
        }
        if let Some((from, p)) = s.drag
            && let Some(slot) = s.layout.items.first()
        {
            // The dragged button follows the pointer.
            // Not `clamp`, which panics if the bar is narrower than a button.
            let start = (p - m as i32 - slot.w / 2).min(s.layout.bar.right() - slot.w).max(s.layout.bar.x);
            let rc = slot_rect(s, Slot { x: start, w: slot.w });
            let (x, y, w, h) = cell(&rc);
            cv.fill_round_rect(x, y, w, h, r4, c.pressed);
            draw_item(&mut cv, from, rc, anim::REST);
        }

        // End: Link, settings.
        let link = s.layout.right[RIGHT_LINK];
        draw_state(&mut cv, Hit::Right(RIGHT_LINK), link);
        let glyph = scale(16, d) as f32;
        let lrc = slot_rect(s, link);
        if vertical {
            let (cx, cy) = centre(&lrc);
            cv.link(cx, cy, glyph, c.text);
        } else {
            let lx = lrc.left as f32 + scale(10, d) as f32;
            cv.link(lx + glyph / 2.0, centre(&lrc).1, glyph, c.text);
            let rc = RECT { left: (lx + glyph) as i32 + scale(6, d), ..lrc };
            cv.text("Link", rc, s.font, c.text, DT_VCENTER | DT_SINGLELINE);
        }
        let gear = s.layout.right[RIGHT_SETTINGS];
        draw_state(&mut cv, Hit::Right(RIGHT_SETTINGS), gear);
        let (gx, gy) = centre(&slot_rect(s, gear));
        cv.gear(gx, gy, scale(8, d) as f32, c.text);

        Some(cv.pix)
    })
    .flatten();
    if let Some(pix) = drawn {
        with_at(index, |s| s.frame = Some(Rc::new(pix)));
        present_frame_at(index);
        super::diagnostics::bar_drawn(started);
    }
}

// ---------------------------------------------------------------- actions

fn click(hit: Hit) {
    match hit {
        Hit::Left(LEFT_ALL) => flyout::toggle_all(hit),
        Hit::Item(_) => {
            if let Some(item) = item(hit) {
                match opens_of(&item) {
                    Some(o) => open_flyout(o, hit),
                    None => {
                        if let Item::App(id) = item {
                            flyout::close();
                            app::launch_app(&id);
                        }
                    }
                }
            }
        }
        Hit::Right(RIGHT_LINK) => {
            flyout::close();
            add_link();
        }
        Hit::Right(_) => {
            flyout::close();
            super::manager::toggle();
        }
        Hit::Left(_) => {}
    }
}

/// "Link": add an app, file, URL or web app and pin it to the strip.
fn add_link() {
    let Some(h) = hwnd() else { return };
    let Some(fields) = super::appdialog::edit(h, &CustomApp::default(), "Add to the strip") else { return };
    let id = app::with(|s| {
        let id = format!("custom:{}", s.cfg.alloc_id());
        s.cfg.custom_apps.push(CustomApp { id: id.clone(), ..fields });
        s.cfg.pin(&id);
        id
    });
    app::rebuild_catalog();
    app::reload_icon(&id);
    app::save();
    super::searchwin::catalog_changed();
    super::manager::catalog_changed();
}

/// Popup menus open away from the strip's edge.
fn menu_align(edge: Edge) -> TRACK_POPUP_MENU_FLAGS {
    match edge {
        Edge::Bottom => TPM_BOTTOMALIGN,
        Edge::Top => TPM_TOPALIGN,
        Edge::Left => TPM_LEFTALIGN,
        Edge::Right => TPM_RIGHTALIGN,
    }
}

/// Right-click menu for one button; the full menu elsewhere.
fn context_menu(hit: Option<Hit>) {
    // A pending hover would otherwise open a flyout over the menu.
    if let Some(h) = hwnd() {
        unsafe {
            let _ = KillTimer(Some(h), TIMER_HOVER);
        }
    }
    flyout::close();
    let item = hit.and_then(item);
    let Some(item) = item else {
        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        if let Some(action) = menu::track(app::main_hwnd(), pt) {
            app::perform(action);
        }
        return;
    };
    const LEFT: usize = 1;
    const RIGHT: usize = 2;
    const UNPIN: usize = 3;
    const MANAGE: usize = 4;
    const LOOK: usize = 5;
    const HIDE: usize = 6;
    const ARRANGE: usize = 7;
    const HIDE_CATEGORY: usize = 8;
    /// The app's recent files and quick actions take ids from here up.
    const EXTRAS: usize = 100;
    let key = key_of(&item);
    // Asking the shell what an app offers takes a moment, so only for apps.
    let extras = match &item {
        Item::App(id) => super::appmenu::extras(id, EXTRAS),
        Item::Category(_) => super::appmenu::Extras::none(),
    };
    let (can_left, can_right) = app::with(|s| {
        let keys = s.cfg.bar_keys();
        let pos = keys.iter().position(|k| *k == key).unwrap_or(0);
        (pos > 0, pos + 1 < keys.len())
    });
    let chosen = unsafe {
        let menu = CreatePopupMenu().unwrap_or_default();
        let mut pos = 0;
        let mut add = |id: usize, text: &str, enabled: bool| {
            let t = wide(text);
            let flags = if enabled { MF_BYPOSITION | MF_STRING } else { MF_BYPOSITION | MF_STRING | MF_GRAYED };
            let _ = InsertMenuW(menu, pos, flags, id, PCWSTR(t.as_ptr()));
            pos += 1;
        };
        let (back, forward) = if edge().vertical() { ("Move up", "Move down") } else { ("Move left", "Move right") };
        add(LEFT, back, can_left);
        add(RIGHT, forward, can_right);
        match item {
            Item::App(_) => add(UNPIN, "Unpin from strip", true),
            // Only off this bar: it stays in the menus and on other bars.
            Item::Category(_) => add(HIDE_CATEGORY, "Hide from this bar", true),
        }
        // The app's recent files and what Windows can do with it.
        if !extras.is_empty() {
            let _ = InsertMenuW(menu, pos, MF_BYPOSITION | MF_SEPARATOR, 0, PCWSTR::null());
            pos += 1;
            for (id, text) in &extras.rows {
                if *id == 0 {
                    let _ = InsertMenuW(menu, pos, MF_BYPOSITION | MF_SEPARATOR, 0, PCWSTR::null());
                } else {
                    let t = wide(text);
                    let _ = InsertMenuW(menu, pos, MF_BYPOSITION | MF_STRING, *id, PCWSTR(t.as_ptr()));
                }
                pos += 1;
            }
        }
        let _ = InsertMenuW(menu, pos, MF_BYPOSITION | MF_SEPARATOR, 0, PCWSTR::null());
        pos += 1;
        let mut add = |id: usize, text: &str| {
            let t = wide(text);
            let _ = InsertMenuW(menu, pos, MF_BYPOSITION | MF_STRING, id, PCWSTR(t.as_ptr()));
            pos += 1;
        };
        add(ARRANGE, "Arrange the bar…");
        add(MANAGE, "Manage categories…");
        add(LOOK, "Appearance…");
        add(HIDE, "Hide icon strip");
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let owner = app::main_hwnd();
        let _ = SetForegroundWindow(owner);
        let id = {
            with(|s| s.menu_up = true);
            let r = TrackPopupMenuEx(
                menu,
                (TPM_RETURNCMD | TPM_RIGHTBUTTON | menu_align(edge())).0,
                pt.x,
                pt.y,
                owner,
                None,
            )
            .0;
            with(|s| s.menu_up = false);
            schedule_hide();
            r
        } as usize;
        let _ = PostMessageW(Some(owner), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        id
    };
    if extras.chosen(chosen) {
        return;
    }
    match chosen {
        LEFT | RIGHT => {
            let delta = if chosen == LEFT { -1 } else { 1 };
            app::with(|s| s.cfg.move_bar_by(&key, delta));
            app::save();
        }
        UNPIN => {
            if let Item::App(id) = &item {
                app::with(|s| s.cfg.unpin(id));
                app::save();
            }
        }
        MANAGE => match &item {
            Item::Category(id) => super::manager::show_category(*id),
            Item::App(_) => super::manager::show(),
        },
        LOOK => super::appearancewin::show(),
        ARRANGE => super::arrangewin::show(),
        HIDE => app::perform(menu::Action::ToggleStrip),
        HIDE_CATEGORY => {
            if let Item::Category(id) = item
                && app::with(|s| crate::bars::show_category(&mut s.cfg, id, false))
            {
                app::save();
            }
        }
        _ => {}
    }
}

/// Files dropped on the strip become custom apps pinned to it.
fn on_drop(drop: HDROP) {
    let mut files = Vec::new();
    unsafe {
        let count = DragQueryFileW(drop, u32::MAX, None);
        for i in 0..count {
            let len = DragQueryFileW(drop, i, None) as usize;
            let mut buf = vec![0u16; len + 1];
            DragQueryFileW(drop, i, Some(&mut buf));
            files.push(std::path::PathBuf::from(ui::from_wide(&buf)));
        }
        DragFinish(drop);
    }
    if files.is_empty() {
        return;
    }
    app::with(|s| {
        for f in &files {
            let id = format!("custom:{}", s.cfg.alloc_id());
            let name =
                f.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| f.display().to_string());
            s.cfg.custom_apps.push(CustomApp {
                id: id.clone(),
                name,
                target: f.display().to_string(),
                ..Default::default()
            });
            s.cfg.pin(&id);
        }
    });
    app::rebuild_catalog();
    app::request_all_icons();
    app::save();
    super::searchwin::catalog_changed();
    super::manager::catalog_changed();
}

// ---------------------------------------------------------------- window proc

fn mouse_xy(lparam: LPARAM) -> (i32, i32) {
    ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32)
}

unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Everything below works on "the bar", which means the one this message
    // came to.
    activate(hwnd);
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_GETOBJECT if let Some(r) = super::access::get_object(hwnd, super::access::Source::Bar, wparam, lparam) => r,
        super::access::WM_APP_ACC_TREE => super::access::tree_message(super::access::Source::Bar, hwnd),
        super::access::WM_APP_ACC_PRESS => {
            // A screen reader pressed a button: as if clicked.
            let hit = read(|s| accessible_hits(s).get(wparam.0).copied()).flatten();
            if let Some(hit) = hit {
                click(hit);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_xy(lparam);
            match hit_at(x, y) {
                // An item: maybe the start of dragging it along the bar.
                Some(Hit::Item(i)) => {
                    with(|s| s.press = Some((i, along(s, x, y))));
                }
                Some(_) => return LRESULT(0),
                // An empty spot: maybe the start of dragging the bar to another edge.
                None => {
                    with(|s| s.bar_press = Some((x, y)));
                }
            }
            unsafe {
                SetCapture(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            // The pointer reached an auto-hidden bar (its line at the edge).
            if with(|s| s.hide_target > 0.0 || s.hide > 0.0).unwrap_or(false) {
                reveal();
            }
            let (x, y) = mouse_xy(lparam);
            let threshold = unsafe { GetSystemMetrics(SM_CXDRAG) }.max(2);
            // Dragging the bar to another edge?
            let moving = with(|s| match s.bar_press {
                Some((x0, y0)) if s.moving || (x - x0).abs() >= threshold || (y - y0).abs() >= threshold => {
                    s.moving = true;
                    s.hover = None;
                    true
                }
                _ => false,
            })
            .unwrap_or(false);
            if moving {
                unsafe {
                    if let Ok(cur) = windows::Win32::UI::WindowsAndMessaging::LoadCursorW(
                        None,
                        windows::Win32::UI::WindowsAndMessaging::IDC_SIZEALL,
                    ) {
                        windows::Win32::UI::WindowsAndMessaging::SetCursor(Some(cur));
                    }
                }
                move_bar();
                return LRESULT(0);
            }
            // Dragging an item along the bar?
            let dragging = with(|s| {
                let pos = along(s, x, y);
                if let Some((from, p0)) = s.press
                    && s.drag.is_none()
                    && (pos - p0).abs() >= threshold
                {
                    s.drag = Some((from, pos));
                    s.hover = None;
                    return Some(true);
                }
                s.drag.as_mut().map(|d| {
                    d.1 = pos;
                    false
                })
            })
            .flatten();
            if let Some(started) = dragging {
                if started {
                    flyout::close();
                    unsafe {
                        let _ = KillTimer(Some(hwnd), TIMER_HOVER);
                    }
                }
                render();
                return LRESULT(0);
            }
            let under = hit_at(x, y);
            let (changed, start_leave, pos) = with(|s| {
                let changed = s.hover != under;
                s.hover = under;
                (changed, !std::mem::replace(&mut s.tracking_leave, true), along(s, x, y))
            })
            .unwrap_or((false, false, 0));
            let entered = match under {
                Some(Hit::Item(i)) if changed => Some(i),
                _ => None,
            };
            anim_pointer(hwnd, Some(pos), entered);
            if start_leave {
                // The pointer came onto the bar: make sure the running marks
                // are current (in case a window notification was missed).
                super::running::window_event(app::main_hwnd());
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                unsafe {
                    let _ = TrackMouseEvent(&mut tme);
                }
            }
            if changed {
                render();
                unsafe {
                    let _ = KillTimer(Some(hwnd), TIMER_HOVER);
                }
                match under.and_then(|h| item(h).and_then(|it| opens_of(&it)).map(|o| (h, o))) {
                    // Categories (and pinned folders) open on hover (immediately if
                    // another flyout is already open, so moving along the bar
                    // switches between them).
                    Some((h, o)) => {
                        if flyout::is_open() {
                            open_flyout(o, h);
                        } else {
                            let ms = app::with(|s| s.cfg.settings.hover_delay_ms);
                            unsafe {
                                SetTimer(Some(hwnd), TIMER_HOVER, ms.max(1), None);
                            }
                        }
                    }
                    _ => flyout::pointer_left_anchor(),
                }
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            with(|s| {
                s.hover = None;
                s.tracking_leave = false;
            });
            anim_pointer(hwnd, None, None);
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_HOVER);
            }
            render();
            flyout::pointer_left_anchor();
            schedule_hide();
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_HIDE_DELAY => {
            hide_now(hwnd);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_HIDE_ANIM => {
            hide_frame(hwnd);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_FULLSCREEN => {
            fullscreen_check();
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_ANIM => {
            let busy = anim_step();
            render();
            if !busy {
                with(|s| s.anim_running = false);
                unsafe {
                    let _ = KillTimer(Some(hwnd), TIMER_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_HOVER => {
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_HOVER);
            }
            if let Some(h) = with(|s| s.hover).flatten()
                && let Some(o) = item(h).and_then(|it| opens_of(&it))
                && pointer_over(h)
            {
                open_flyout(o, h);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let (x, y) = mouse_xy(lparam);
            let (press, drag, bar_press, moved) =
                with(|s| (s.press.take(), s.drag.take(), s.bar_press.take(), std::mem::take(&mut s.moving)))
                    .unwrap_or_default();
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_HOVER);
                if press.is_some() || bar_press.is_some() {
                    let _ = ReleaseCapture();
                }
            }
            if moved {
                app::save();
                super::appearancewin::settings_changed();
            } else if let Some((from, _)) = drag {
                drop_item(from, x, y);
            } else if let Some(h) = hit_at(x, y) {
                click(h);
            } else {
                flyout::close();
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            // Capture lost mid-drag (another window took it): cancel.
            let moved = with(|s| {
                s.bar_press = None;
                std::mem::take(&mut s.moving)
            })
            .unwrap_or(false);
            if moved {
                app::save();
                super::appearancewin::settings_changed();
            }
            if with(|s| s.press.take().is_some() | s.drag.take().is_some()).unwrap_or(false) {
                render();
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            let (x, y) = mouse_xy(lparam);
            context_menu(hit_at(x, y));
            LRESULT(0)
        }
        WM_DROPFILES => {
            on_drop(HDROP(wparam.0 as *mut _));
            LRESULT(0)
        }
        WM_APP_APPBAR => {
            match wparam.0 as u32 {
                ABN_POSCHANGED | ABN_STATECHANGE => {
                    if let Some(i) = index_of(hwnd) {
                        reposition_at(i);
                    }
                }
                // The shell says something went full screen, or stopped
                // being. It is only a hint: `fullscreen_check` looks for
                // itself, per monitor.
                ABN_FULLSCREENAPP => fullscreen_check(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_PAINT if read(|s| s.backdrop.on()).unwrap_or(false) => {
            on_paint(hwnd);
            LRESULT(0)
        }
        // DWM paints the backdrop; filling the background would cover it.
        WM_ERASEBKGND if read(|s| s.backdrop.on()).unwrap_or(false) => LRESULT(1),
        WM_DPICHANGED => {
            if let Some(i) = index_of(hwnd) {
                reposition_at(i);
            }
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            // A monitor was attached, detached or rearranged: there may now be
            // one bar too many or too few. Each bar gets this message, so only
            // the first one through does the work.
            display_changed();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
