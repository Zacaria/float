#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

mod reminder;
mod usage;

use base64::{engine::general_purpose, Engine};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf, sync::atomic::AtomicUsize, time::Duration};
use tauri::menu::{
    CheckMenuItem, CheckMenuItemBuilder, MenuBuilder, MenuItem, MenuItemBuilder, SubmenuBuilder,
};
use tauri::{
    async_runtime,
    window::{Effect, EffectsBuilder},
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WindowEvent, Wry,
};
use tauri_plugin_dialog::DialogExt;
use tokio::time::sleep;

#[cfg(target_os = "macos")]
use objc2_app_kit::NSWindow;
#[cfg(target_os = "windows")]
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{SetLayeredWindowAttributes, LWA_ALPHA},
};

const SETTINGS_WINDOW_LABEL: &str = "settings";
const REMINDER_WINDOW_LABEL: &str = "reminder";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum WindowSizeUnits {
    Logical,
    Physical,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct PersistedState {
    usage_stats_enabled: bool,
    install_id: Option<String>,
    usage_last_ping_ms: Option<u64>,
    // Stored under a new key so the notice shows once more now that actions are counted.
    #[serde(rename = "usage_actions_notice_seen")]
    usage_notice_seen: bool,
    aspect_lock: bool,
    click_through: bool,
    slideshow_enabled: bool,
    slideshow_interval_ms: u64,
    opacity_percent: u8,
    blur_enabled: bool,
    reminder_enabled: bool,
    reminder_folder: Option<String>,
    reminder_interval_min: u64,
    reminder_display_s: u64,
    reminder_next_index: usize,
    reminder_require_done: bool,
    reminder_day: Option<String>,
    reminder_done_today: u32,
    reminder_skipped_today: u32,
    window_w: Option<f64>,
    window_h: Option<f64>,
    window_size_units: Option<WindowSizeUnits>,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            usage_stats_enabled: true,
            install_id: None,
            usage_last_ping_ms: None,
            usage_notice_seen: false,
            aspect_lock: false,
            click_through: false,
            slideshow_enabled: false,
            slideshow_interval_ms: 5000,
            opacity_percent: 100,
            blur_enabled: false,
            reminder_enabled: false,
            reminder_folder: None,
            reminder_interval_min: 30,
            reminder_display_s: 60,
            reminder_next_index: 0,
            reminder_require_done: false,
            reminder_day: None,
            reminder_done_today: 0,
            reminder_skipped_today: 0,
            window_w: None,
            window_h: None,
            window_size_units: None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
struct ActiveFilePayload {
    path: Option<String>,
    index: Option<usize>,
    total: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
struct SettingsPayload {
    usage_stats_enabled: bool,
    usage_notice_pending: bool,
    aspect_lock: bool,
    click_through: bool,
    slideshow_enabled: bool,
    slideshow_interval_ms: u64,
    opacity_percent: u8,
    blur_enabled: bool,
    blur_supported: bool,
    reminder_enabled: bool,
    reminder_folder: Option<String>,
    reminder_interval_min: u64,
    reminder_display_s: u64,
    reminder_next_index: usize,
    reminder_require_done: bool,
    reminder_done_today: u32,
    reminder_skipped_today: u32,
    reminder_file_count: usize,
    reminder_next_file: Option<String>,
}

#[derive(Clone, Debug)]
struct SelectionState {
    files: Vec<String>,
    active: usize,
}

#[derive(thiserror::Error, Debug)]
enum Error {
    #[error("no config dir available")]
    NoConfigDir,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("serde: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("tauri: {0}")]
    Tauri(#[from] tauri::Error),
}

struct AppState {
    settings: Mutex<PersistedState>,
    aspect_ratio: Mutex<HashMap<String, f64>>, // per-window aspect ratio
    aspect_toggle: Mutex<Option<CheckMenuItem<Wry>>>,
    click_through_toggle: Mutex<Option<CheckMenuItem<Wry>>>,
    slideshow_toggle: Mutex<Option<CheckMenuItem<Wry>>>,
    reminder_toggle: Mutex<Option<CheckMenuItem<Wry>>>,
    reminder_today: Mutex<Option<MenuItem<Wry>>>,
    reminder_task: Mutex<Option<async_runtime::JoinHandle<()>>>,
    reminder_hide_task: Mutex<Option<async_runtime::JoinHandle<()>>>,
    pending_save: Mutex<HashMap<String, async_runtime::JoinHandle<()>>>,
    selections: Mutex<HashMap<String, SelectionState>>, // per-window selections
    last_focused_window: Mutex<Option<String>>,         // label of last focused viewer window
    window_counter: AtomicUsize,
}

fn is_image_path(path: &str) -> bool {
    let ext = PathBuf::from(path)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());
    matches!(
        ext.as_deref(),
        Some("png")
            | Some("jpg")
            | Some("jpeg")
            | Some("gif")
            | Some("webp")
            | Some("bmp")
            | Some("tif")
            | Some("tiff")
            | Some("heic")
            | Some("mp4")
            | Some("mov")
            | Some("m4v")
            | Some("webm")
    )
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            settings: Mutex::new(PersistedState::default()),
            aspect_ratio: Mutex::new(HashMap::new()),
            aspect_toggle: Mutex::new(None),
            click_through_toggle: Mutex::new(None),
            slideshow_toggle: Mutex::new(None),
            reminder_toggle: Mutex::new(None),
            reminder_today: Mutex::new(None),
            reminder_task: Mutex::new(None),
            reminder_hide_task: Mutex::new(None),
            pending_save: Mutex::new(HashMap::new()),
            selections: Mutex::new(HashMap::new()),
            last_focused_window: Mutex::new(None),
            window_counter: AtomicUsize::new(0),
        }
    }
}

fn config_path(app: &AppHandle) -> Result<PathBuf, Error> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|_| Error::NoConfigDir)?;
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    Ok(dir.join("settings.json"))
}

fn load_state(app: &AppHandle) -> PersistedState {
    if let Ok(path) = config_path(app) {
        if path.exists() {
            if let Ok(bytes) = fs::read(path) {
                if let Ok(s) = serde_json::from_slice::<PersistedState>(&bytes) {
                    return s;
                }
            }
        }
    }
    PersistedState::default()
}

fn logical_outer_size(win: &WebviewWindow) -> Option<(f64, f64)> {
    if let (Ok(size), Ok(scale_factor)) = (win.outer_size(), win.scale_factor()) {
        let safe_scale = if scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };
        return Some((
            (size.width as f64) / safe_scale,
            (size.height as f64) / safe_scale,
        ));
    }
    None
}

fn write_state(app: &AppHandle, settings: &PersistedState) -> Result<(), Error> {
    fs::write(config_path(app)?, serde_json::to_vec_pretty(settings)?)?;
    Ok(())
}

enum Save {
    ViewerSize,
    Settings(PersistedState),
    // Menu toggles and automatic reminder advances also apply in memory if the write fails.
    BestEffort(PersistedState),
}

fn state_for_save(
    current: &PersistedState,
    update: Save,
    size: Option<(f64, f64, WindowSizeUnits)>,
) -> PersistedState {
    let mut next = match update {
        Save::ViewerSize => current.clone(),
        Save::Settings(next) | Save::BestEffort(next) => next,
    };
    if let Some((width, height, units)) = size {
        next.window_w = Some(width);
        next.window_h = Some(height);
        next.window_size_units = Some(units);
    } else {
        // A settings update may have been prepared before the last resize.
        next.window_w = current.window_w;
        next.window_h = current.window_h;
        next.window_size_units = current.window_size_units.clone();
    }
    next
}

// Callers already holding settings use write_state directly. Querying the
// window can wait on the main thread, so measure before taking the lock.
fn save_state(app: &AppHandle, win: Option<&WebviewWindow>, update: Save) -> Result<(), Error> {
    let size = win
        .filter(|win| is_viewer_window_label(win.label()))
        .and_then(|win| {
            logical_outer_size(win)
                .map(|(w, h)| (w, h, WindowSizeUnits::Logical))
                .or_else(|| {
                    let size = win.outer_size().ok()?;
                    Some((
                        size.width as f64,
                        size.height as f64,
                        WindowSizeUnits::Physical,
                    ))
                })
        });
    if let Some(state) = app.try_state::<AppState>() {
        let mut settings = state.settings.lock();
        let best_effort = matches!(update, Save::BestEffort(_));
        let next = state_for_save(&settings, update, size);
        let result = write_state(app, &next);
        if result.is_ok() || best_effort {
            *settings = next;
        }
        result
    } else {
        write_state(app, &state_for_save(&load_state(app), update, size))
    }
}

fn schedule_size_save(app: AppHandle, label: String, win: WebviewWindow) {
    if let Some(state) = app.try_state::<AppState>() {
        let mut pending = state.pending_save.lock();
        if let Some(handle) = pending.remove(&label) {
            handle.abort();
        }
        let app_for_task = app.clone();
        let win_for_task = win.clone();
        let label_for_task = label.clone();
        let handle = async_runtime::spawn(async move {
            sleep(Duration::from_millis(500)).await;
            let _ = save_state(&app_for_task, Some(&win_for_task), Save::ViewerSize);
            if let Some(state) = app_for_task.try_state::<AppState>() {
                state.pending_save.lock().remove(&label_for_task);
            }
        });
        pending.insert(label, handle);
    }
}

fn blur_supported() -> bool {
    cfg!(target_os = "windows")
}

fn reminder_files(settings: &PersistedState) -> Vec<PathBuf> {
    settings
        .reminder_folder
        .as_ref()
        .map(|p| reminder::list_media(std::path::Path::new(p)))
        .unwrap_or_default()
}

fn settings_payload(settings: &PersistedState) -> SettingsPayload {
    let files = reminder_files(settings);
    let next = if files.is_empty() {
        None
    } else {
        files.get(settings.reminder_next_index % files.len())
    };
    SettingsPayload {
        usage_stats_enabled: settings.usage_stats_enabled,
        usage_notice_pending: !settings.usage_notice_seen && settings.usage_stats_enabled,
        aspect_lock: settings.aspect_lock,
        click_through: settings.click_through,
        slideshow_enabled: settings.slideshow_enabled,
        slideshow_interval_ms: settings.slideshow_interval_ms,
        opacity_percent: settings.opacity_percent,
        blur_enabled: settings.blur_enabled,
        blur_supported: blur_supported(),
        reminder_enabled: settings.reminder_enabled,
        reminder_folder: settings.reminder_folder.clone(),
        reminder_interval_min: settings.reminder_interval_min,
        reminder_display_s: settings.reminder_display_s,
        reminder_next_index: settings.reminder_next_index,
        reminder_require_done: settings.reminder_require_done,
        reminder_done_today: settings.reminder_done_today,
        reminder_skipped_today: settings.reminder_skipped_today,
        reminder_file_count: files.len(),
        reminder_next_file: next
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string()),
    }
}

fn roll_reminder_day(settings: &mut PersistedState) -> bool {
    reminder::roll_day(
        &mut settings.reminder_day,
        &mut settings.reminder_done_today,
        &mut settings.reminder_skipped_today,
        &chrono::Local::now().format("%Y-%m-%d").to_string(),
    )
}

fn refresh_reminder_today(app: &AppHandle, settings: &PersistedState) {
    if let Some(item) = app.state::<AppState>().reminder_today.lock().clone() {
        let _ = item.set_text(reminder::today_label(
            settings.reminder_done_today,
            settings.reminder_skipped_today,
        ));
    }
}

fn emit_settings_changed(app: &AppHandle, settings: &PersistedState) {
    let payload = settings_payload(settings);
    for (_, window) in app.webview_windows() {
        let _ = window.emit("settings-changed", payload.clone());
    }
}

fn is_settings_window_label(label: &str) -> bool {
    label == SETTINGS_WINDOW_LABEL
}

fn is_viewer_window_label(label: &str) -> bool {
    !is_settings_window_label(label) && label != REMINDER_WINDOW_LABEL
}

fn viewer_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .filter_map(|(label, window)| is_viewer_window_label(&label).then_some(window))
        .collect()
}

fn reminders_running(settings: &PersistedState) -> bool {
    settings.reminder_enabled && !reminder_files(settings).is_empty()
}

fn hide_viewer_windows(app: &AppHandle) {
    for window in viewer_windows(app) {
        let _ = window.hide();
    }
}

fn show_window(window: &WebviewWindow) {
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

/// Bring the viewers back: the hidden ones, or a fresh window if none is left.
fn show_viewer_windows(app: &AppHandle) {
    let windows = viewer_windows(app);
    if windows.is_empty() {
        let _ = spawn_empty_window(app);
    }
    for window in windows {
        show_window(&window);
    }
}

fn track(app: &AppHandle, use_case: usage::UseCase) {
    let settings = app.state::<AppState>().settings.lock().clone();
    if let Some(mut ping) =
        usage::build_ping(&settings, "click", &app.package_info().version.to_string())
    {
        ping.use_case = Some(use_case);
        usage::send(usage::endpoint(), ping);
    }
}

fn apply_viewer_change(app: &AppHandle, was_running: bool, now_running: bool) {
    match reminder::viewer_change(was_running, now_running) {
        Some(reminder::ViewerChange::Hide) => {
            hide_viewer_windows(app);
            track(app, usage::REMINDER_STARTED);
        }
        Some(reminder::ViewerChange::Show) => show_viewer_windows(app),
        None => {}
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn opacity_factor(settings: &PersistedState) -> f64 {
    (settings.opacity_percent.clamp(35, 100) as f64) / 100.0
}

#[cfg(target_os = "macos")]
fn apply_native_window_opacity(window: &WebviewWindow, settings: &PersistedState) {
    if let Ok(ns_window) = window.ns_window() {
        unsafe {
            let window: &NSWindow = &*ns_window.cast();
            window.setAlphaValue(opacity_factor(settings));
        }
    }
}

#[cfg(target_os = "windows")]
fn apply_native_window_opacity(window: &WebviewWindow, settings: &PersistedState) {
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let alpha = (opacity_factor(settings) * 255.0).round() as u8;
            let _ = SetLayeredWindowAttributes(hwnd.0 as HWND, 0, alpha, LWA_ALPHA);
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn apply_native_window_opacity(_window: &WebviewWindow, _settings: &PersistedState) {}

fn apply_window_appearance(window: &WebviewWindow, settings: &PersistedState) {
    apply_native_window_opacity(window, settings);

    let result = if blur_supported() && settings.blur_enabled {
        window.set_effects(EffectsBuilder::new().effect(Effect::Blur).build())
    } else {
        window.set_effects(None::<tauri::utils::config::WindowEffectsConfig>)
    };

    if let Err(err) = result {
        eprintln!("window effects update failed: {err}");
    }
}

fn apply_window_appearance_to_all_windows(app: &AppHandle, settings: &PersistedState) {
    for window in viewer_windows(app) {
        apply_window_appearance(&window, settings);
    }
}

fn open_settings_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_WINDOW_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    let builder = tauri::WebviewWindowBuilder::new(
        app,
        SETTINGS_WINDOW_LABEL,
        WebviewUrl::App("settings.html".into()),
    )
    .title("Float Settings")
    .visible(true)
    .focused(true)
    .resizable(true)
    .decorations(true)
    .inner_size(540.0, 680.0)
    .always_on_top(false);

    match builder.build() {
        Ok(window) => {
            let _ = window.set_focus();
            if let Some(state) = app.try_state::<AppState>() {
                let payload = settings_payload(&state.settings.lock().clone());
                let _ = window.emit("settings-changed", payload);
            }
        }
        Err(err) => eprintln!("failed to open settings window: {err}"),
    }
}

fn create_viewer_window(app: &AppHandle) -> Result<WebviewWindow, Error> {
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        next_window_label(app),
        WebviewUrl::App("index.html".into()),
    )
    .title("Float")
    .visible(true)
    .focused(true)
    .resizable(true)
    .decorations(false)
    .inner_size(400.0, 400.0);

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let builder = builder.transparent(true);
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let builder = builder;

    let window = builder.build()?;
    let label = window.label().to_string();

    apply_initial_window_state(app, &window);
    wire_window_events(app, &window);
    if let Some(state) = app.try_state::<AppState>() {
        state.selections.lock().remove(&label);
        state.aspect_ratio.lock().remove(&label);
        state.last_focused_window.lock().replace(label);
    }
    let _ = window.set_focus();
    Ok(window)
}

fn spawn_empty_window(app: &AppHandle) -> Result<(), Error> {
    create_viewer_window(app).map(|_| ())
}

fn reset_cache(app: &AppHandle) -> Result<(), Error> {
    if let Some(state) = app.try_state::<AppState>() {
        // Cancel pending saves to avoid rewriting the file after deletion.
        for (_label, handle) in state.pending_save.lock().drain() {
            handle.abort();
        }
        {
            let mut settings = state.settings.lock();
            let reset = PersistedState {
                usage_stats_enabled: settings.usage_stats_enabled,
                install_id: settings.install_id.clone(),
                usage_last_ping_ms: settings.usage_last_ping_ms,
                usage_notice_seen: settings.usage_notice_seen,
                ..Default::default()
            };
            write_state(app, &reset)?;
            *settings = reset;
        }
        state.aspect_ratio.lock().clear();
        state.selections.lock().clear();
        state.last_focused_window.lock().take();
        // Sync menu toggles to defaults
        if let Some(toggle) = state.aspect_toggle.lock().clone() {
            let _ = toggle.set_checked(false);
        }
        if let Some(toggle) = state.click_through_toggle.lock().clone() {
            let _ = toggle.set_checked(false);
        }
        if let Some(toggle) = state.slideshow_toggle.lock().clone() {
            let _ = toggle.set_checked(false);
        }
    }
    if let Some(state) = app.try_state::<AppState>() {
        refresh_reminder_today(app, &state.settings.lock().clone());
    }
    restart_reminder(app);
    for (_, window) in app.webview_windows() {
        let _ = window.close();
    }
    spawn_empty_window(app)?;
    Ok(())
}

fn focused_any_window(app: &AppHandle) -> Option<WebviewWindow> {
    let mut focused = None;
    for (_label, window) in app.webview_windows() {
        if let Ok(true) = window.is_focused() {
            focused = Some(window);
            break;
        }
    }
    focused.or_else(|| app.get_webview_window("main"))
}

fn focused_viewer_window(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(window) = focused_any_window(app).filter(|win| is_viewer_window_label(win.label()))
    {
        return Some(window);
    }

    if let Some(state) = app.try_state::<AppState>() {
        if let Some(label) = state.last_focused_window.lock().clone() {
            if let Some(window) = app.get_webview_window(&label) {
                return Some(window);
            }
        }
    }

    for (label, window) in app.webview_windows() {
        if is_viewer_window_label(&label) && matches!(window.is_focused(), Ok(true)) {
            return Some(window);
        }
    }

    app.get_webview_window("main")
}

fn active_file_for_window(app: &AppHandle, label: &str) -> Option<String> {
    if let Some(state) = app.try_state::<AppState>() {
        let selections = state.selections.lock();
        if let Some(sel) = selections.get(label) {
            return sel.files.get(sel.active).cloned();
        }
    }
    None
}

fn active_file_event_name(label: &str) -> String {
    format!("active-file-changed:{label}")
}

fn file_selected_event_name(label: &str) -> String {
    format!("file-selected:{label}")
}

fn emit_active_file(window: &WebviewWindow, payload: ActiveFilePayload) {
    let active_event = active_file_event_name(window.label());
    let file_selected_event = file_selected_event_name(window.label());
    let _ = window.emit(&active_event, payload.clone());
    let _ = window.emit(
        &file_selected_event,
        ActiveFilePayload {
            path: payload.path.clone(),
            index: None,
            total: None,
        },
    );
}

fn aspect_ratio_from_dimensions(dimensions: Option<(u32, u32)>) -> Option<f64> {
    let (width, height) = dimensions?;
    (height > 0).then(|| width as f64 / height as f64)
}

fn update_aspect_ratio(
    aspect_ratios: &mut HashMap<String, f64>,
    label: &str,
    dimensions: Option<(u32, u32)>,
) {
    if let Some(ratio) = aspect_ratio_from_dimensions(dimensions) {
        aspect_ratios.insert(label.to_string(), ratio);
    } else {
        aspect_ratios.remove(label);
    }
}

fn apply_active_file(
    app: &AppHandle,
    window: &WebviewWindow,
    selection: &SelectionState,
) -> Option<String> {
    let path_str = selection.files.get(selection.active)?.clone();
    if !is_image_path(&path_str) {
        return None;
    }
    let path = PathBuf::from(&path_str);
    if let Err(err) = app.asset_protocol_scope().allow_file(&path) {
        eprintln!("could not grant media access: {err}");
    }
    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
        let _ = window.set_title(&format!("Float — {}", name));
    }

    // Cache aspect ratio per window when dimensions are available.
    // Clear stale values for formats that image_dimensions cannot decode, such
    // as video files and images without an enabled decoder.
    if let Some(state) = app.try_state::<AppState>() {
        update_aspect_ratio(
            &mut state.aspect_ratio.lock(),
            window.label(),
            image::image_dimensions(&path).ok(),
        );
    }

    // Persist viewer size without treating the active file as shared settings state.
    let _ = save_state(app, Some(window), Save::ViewerSize);

    emit_active_file(
        window,
        ActiveFilePayload {
            path: Some(path_str.clone()),
            index: Some(selection.active),
            total: Some(selection.files.len()),
        },
    );

    Some(path_str)
}

fn apply_selection(app: &AppHandle, window: &WebviewWindow, files: Vec<String>) -> Option<String> {
    let files: Vec<String> = files.into_iter().filter(|p| is_image_path(p)).collect();
    if files.is_empty() {
        emit_active_file(
            window,
            ActiveFilePayload {
                path: None,
                index: None,
                total: Some(0),
            },
        );
        return None;
    }
    let selection = SelectionState { files, active: 0 };
    if let Some(state) = app.try_state::<AppState>() {
        state
            .selections
            .lock()
            .insert(window.label().to_string(), selection.clone());
    }
    apply_active_file(app, window, &selection)
}

fn wrapped_selection_index(current: usize, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }

    let len = len as isize;
    let next = (current as isize + delta).rem_euclid(len);
    Some(next as usize)
}

fn navigate_selection(app: &AppHandle, window: &WebviewWindow, delta: isize) -> Option<String> {
    if let Some(state) = app.try_state::<AppState>() {
        let mut selections = state.selections.lock();
        if let Some(sel) = selections.get_mut(window.label()) {
            let len = sel.files.len();
            if let Some(next_index) = wrapped_selection_index(sel.active, len, delta) {
                if next_index != sel.active {
                    sel.active = next_index;
                    return apply_active_file(app, window, sel);
                }
                return None;
            }
            return None;
        }
    }
    None
}

fn apply_click_through_to_window(window: &WebviewWindow, enabled: bool) {
    #[allow(deprecated)]
    let _ = window.set_ignore_cursor_events(enabled);
}

fn apply_click_through_to_all_windows(app: &AppHandle, enabled: bool) {
    for win in viewer_windows(app) {
        apply_click_through_to_window(&win, enabled);
    }
}

fn apply_initial_window_state(app: &AppHandle, window: &WebviewWindow) {
    let _ = window.set_always_on_top(true);

    let st = load_state(app);
    if let (Some(w), Some(h)) = (st.window_w, st.window_h) {
        let logical_size = match st
            .window_size_units
            .clone()
            .unwrap_or(WindowSizeUnits::Physical)
        {
            WindowSizeUnits::Logical => Some((w, h)),
            WindowSizeUnits::Physical => {
                if let Ok(scale_factor) = window.scale_factor() {
                    let safe_scale = if scale_factor > 0.0 {
                        scale_factor
                    } else {
                        1.0
                    };
                    Some((w / safe_scale, h / safe_scale))
                } else {
                    None
                }
            }
        };
        if let Some((logical_w, logical_h)) = logical_size {
            let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                width: logical_w,
                height: logical_h,
            }));
        }
    }

    apply_click_through_to_window(window, st.click_through);
    apply_window_appearance(window, &st);
}

/// Size (physical pixels) that keeps `width` and restores `ratio`, or `None`
/// when the window already has that ratio.
///
/// `set_size` is asynchronous on macOS, so every correction comes back as a new
/// `Resized` event. Returning `None` for an already-corrected size is what stops
/// that loop; a correction must never change the width, or the loop would grow
/// the window until AppKit aborts (the 0.2.3 crash under `set size`).
fn aspect_locked_size(width: u32, height: u32, ratio: f64) -> Option<(u32, u32)> {
    if width == 0 || !ratio.is_finite() || ratio <= 0.0 {
        return None;
    }
    let target = (width as f64 / ratio).round().max(1.0);
    // Allow a couple of pixels: AppKit rounds frames to whole points.
    if (height as f64 - target).abs() <= 2.0 {
        return None;
    }
    Some((width, target as u32))
}

fn wire_window_events(app_handle: &AppHandle, window: &WebviewWindow) {
    let label = window.label().to_string();
    let app_for_event = app_handle.clone();
    window.on_window_event(move |e| match e {
        WindowEvent::Resized(size) => {
            if !is_viewer_window_label(&label) {
                return;
            }
            if let Some(state) = app_for_event.try_state::<AppState>() {
                let aspect_lock = state.settings.lock().aspect_lock;
                if aspect_lock {
                    let ratio = state.aspect_ratio.lock().get(&label).copied();
                    if let Some((width, height)) =
                        ratio.and_then(|r| aspect_locked_size(size.width, size.height, r))
                    {
                        if let Some(win) = app_for_event.get_webview_window(&label) {
                            // `Resized` reports physical pixels: answer in physical pixels.
                            let _ = win.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                                width,
                                height,
                            }));
                        }
                    }
                }
                if let Some(win) = app_for_event.get_webview_window(&label) {
                    schedule_size_save(app_for_event.clone(), label.clone(), win);
                }
            }
        }
        WindowEvent::Focused(true) => {
            if is_viewer_window_label(&label) {
                if let Some(state) = app_for_event.try_state::<AppState>() {
                    *state.last_focused_window.lock() = Some(label.clone());
                    if let Some(win) = app_for_event.get_webview_window(&label) {
                        let _ = save_state(&app_for_event, Some(&win), Save::ViewerSize);
                    }
                }
            }
        }
        WindowEvent::Destroyed => {
            if is_viewer_window_label(&label) {
                if let Some(state) = app_for_event.try_state::<AppState>() {
                    if let Some(handle) = state.pending_save.lock().remove(&label) {
                        handle.abort();
                    }
                    state.selections.lock().remove(&label);
                    state.aspect_ratio.lock().remove(&label);

                    let mut last_focused = state.last_focused_window.lock();
                    if last_focused.as_deref() == Some(label.as_str()) {
                        last_focused.take();
                    }
                }
            }
        }
        _ => {}
    });
}

fn viewer_window_for_label(app: &AppHandle, label: Option<&str>) -> Option<WebviewWindow> {
    label
        .and_then(|label| app.get_webview_window(label))
        .filter(|window| is_viewer_window_label(window.label()))
}

#[tauri::command]
async fn choose_file(app: AppHandle, window: WebviewWindow) -> Option<String> {
    pick_and_apply_selection(app, Some(window.label().to_string()))
}

#[tauri::command]
fn current_window_label(window: WebviewWindow) -> String {
    window.label().to_string()
}

#[tauri::command]
fn mark_active_viewer(app: AppHandle, window: WebviewWindow) {
    if !is_viewer_window_label(window.label()) {
        return;
    }
    if let Some(state) = app.try_state::<AppState>() {
        *state.last_focused_window.lock() = Some(window.label().to_string());
    }
}

#[tauri::command]
fn previous_file(app: AppHandle) -> Option<String> {
    if let Some(win) = focused_viewer_window(&app) {
        return navigate_selection(&app, &win, -1);
    }
    None
}

#[tauri::command]
fn next_file(app: AppHandle) -> Option<String> {
    if let Some(win) = focused_viewer_window(&app) {
        return navigate_selection(&app, &win, 1);
    }
    None
}

#[tauri::command]
fn load_image_data(path: String) -> Result<String, String> {
    if !is_image_path(&path) {
        return Err("unsupported file type".into());
    }
    let path_buf = PathBuf::from(&path);
    if !path_buf.exists() {
        return Err("file does not exist".into());
    }
    let bytes = fs::read(&path_buf).map_err(|e| format!("read error: {e}"))?;
    let mime = match path_buf
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("mp4") => "video/mp4",
        Some("mov") => "video/quicktime",
        Some("m4v") => "video/x-m4v",
        Some("webm") => "video/webm",
        _ => "application/octet-stream",
    };
    let encoded = general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{encoded}"))
}

#[tauri::command]
fn fit_now(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    let path = active_file_for_window(&app, window.label()).map(PathBuf::from);

    let path = match path {
        Some(p) => p,
        None => return Ok(()),
    };

    let img = image::image_dimensions(&path)
        .map_err(|e| format!("failed to read image dimensions: {e}"))?;
    let (img_w, img_h) = (img.0 as f64, img.1 as f64);
    if img_w <= 0.0 || img_h <= 0.0 {
        return Ok(());
    }
    let aspect = img_w / img_h;

    // Anchor on the current larger window dimension and adjust the other down to match aspect.
    // Convert to logical units first so high-DPI windows don't double in size when resizing.
    if let (Ok(size), Ok(scale_factor)) = (window.outer_size(), window.scale_factor()) {
        let cur_w = (size.width as f64) / scale_factor;
        let cur_h = (size.height as f64) / scale_factor;
        let min_dim = 50.0_f64;
        let (mut new_w, mut new_h) = if cur_w >= cur_h {
            let mut target_w = cur_w;
            let mut target_h = target_w / aspect;
            if target_h > cur_h && target_h > 0.0 {
                let scale = cur_h / target_h;
                target_w *= scale;
                target_h = cur_h;
            }
            (target_w, target_h)
        } else {
            let mut target_h = cur_h;
            let mut target_w = target_h * aspect;
            if target_w > cur_w && target_w > 0.0 {
                let scale = cur_w / target_w;
                target_h *= scale;
                target_w = cur_w;
            }
            (target_w, target_h)
        };

        new_w = new_w.max(min_dim);
        new_h = new_h.max(min_dim);

        let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
            width: new_w,
            height: new_h,
        }));
        if let Some(state) = app.try_state::<AppState>() {
            state
                .aspect_ratio
                .lock()
                .insert(window.label().to_string(), aspect);
        }
    }
    Ok(())
}

#[tauri::command]
fn get_settings(app: AppHandle) -> SettingsPayload {
    if let Some(state) = app.try_state::<AppState>() {
        settings_payload(&state.settings.lock().clone())
    } else {
        settings_payload(&load_state(&app))
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[tauri::command]
fn ack_usage_notice(app: AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock();
    settings.usage_notice_seen = true;
    write_state(&app, &settings).map_err(|e| e.to_string())
}

#[derive(Default, Deserialize)]
struct SettingsUpdate {
    usage_stats_enabled: Option<bool>,
    aspect_lock: Option<bool>,
    click_through: Option<bool>,
    slideshow_enabled: Option<bool>,
    slideshow_interval_ms: Option<u64>,
    opacity_percent: Option<u8>,
    blur_enabled: Option<bool>,
    reminder_enabled: Option<bool>,
    reminder_folder: Option<String>,
    reminder_interval_min: Option<u64>,
    reminder_display_s: Option<u64>,
    reminder_next_index: Option<usize>,
    reminder_require_done: Option<bool>,
}

#[tauri::command]
fn set_settings(app: AppHandle, update: SettingsUpdate) -> Result<SettingsPayload, String> {
    let maybe_viewer = focused_viewer_window(&app);
    let mut st = if let Some(state) = app.try_state::<AppState>() {
        state.settings.lock().clone()
    } else {
        load_state(&app)
    };
    let was_running = reminders_running(&st);
    let slideshow_was_enabled = st.slideshow_enabled;
    if let Some(enabled) = update.usage_stats_enabled {
        st.usage_stats_enabled = enabled;
    }
    let reminder_changed = update.reminder_enabled.is_some()
        || update.reminder_folder.is_some()
        || update.reminder_interval_min.is_some()
        || update.reminder_display_s.is_some()
        || update.reminder_next_index.is_some()
        || update.reminder_require_done.is_some();
    if let Some(v) = update.reminder_require_done {
        st.reminder_require_done = v;
    }
    if let Some(v) = update.reminder_enabled {
        st.reminder_enabled = v;
    }
    if let Some(v) = update.reminder_next_index {
        st.reminder_next_index = v;
    }
    if let Some(v) = update.reminder_folder {
        if st.reminder_folder.as_ref() != Some(&v) {
            st.reminder_folder = Some(v);
            st.reminder_next_index = 0;
        }
    }
    if let Some(v) = update.reminder_interval_min {
        st.reminder_interval_min = reminder::clamp_interval_min(v);
    }
    if let Some(v) = update.reminder_display_s {
        st.reminder_display_s = v;
    }
    st.reminder_display_s =
        reminder::clamp_display_s(st.reminder_display_s, st.reminder_interval_min);
    if let Some(v) = update.aspect_lock {
        st.aspect_lock = v;
        if let Some(state) = app.try_state::<AppState>() {
            if let Some(toggle) = state.aspect_toggle.lock().clone() {
                let _ = toggle.set_checked(v);
            }
        }
    }
    if let Some(v) = update.click_through {
        st.click_through = v;
        apply_click_through_to_all_windows(&app, v);
        if let Some(state) = app.try_state::<AppState>() {
            if let Some(toggle) = state.click_through_toggle.lock().clone() {
                let _ = toggle.set_checked(v);
            }
        }
    }
    if let Some(v) = update.slideshow_enabled {
        st.slideshow_enabled = v;
        if let Some(state) = app.try_state::<AppState>() {
            if let Some(toggle) = state.slideshow_toggle.lock().clone() {
                let _ = toggle.set_checked(v);
            }
        }
    }
    if let Some(v) = update.slideshow_interval_ms {
        st.slideshow_interval_ms = v.clamp(1000, 60000);
    }
    if let Some(v) = update.opacity_percent {
        st.opacity_percent = v.clamp(35, 100);
        apply_window_appearance_to_all_windows(&app, &st);
    }
    if let Some(v) = update.blur_enabled {
        st.blur_enabled = v;
        apply_window_appearance_to_all_windows(&app, &st);
    }
    save_state(&app, maybe_viewer.as_ref(), Save::Settings(st.clone()))
        .map_err(|e| e.to_string())?;
    emit_settings_changed(&app, &st);
    if !slideshow_was_enabled && st.slideshow_enabled {
        track(&app, usage::SLIDESHOW_STARTED);
    }
    if reminder_changed {
        apply_viewer_change(&app, was_running, reminders_running(&st));
        restart_reminder(&app);
    }
    Ok(settings_payload(&st))
}

fn hide_reminder(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(REMINDER_WINDOW_LABEL) {
        let _ = window.emit("reminder-hidden", ());
        let _ = window.hide();
    }
}

#[tauri::command]
fn dismiss_reminder(app: AppHandle) {
    if let Some(handle) = app.state::<AppState>().reminder_hide_task.lock().take() {
        handle.abort();
    }
    hide_reminder(&app);
    #[cfg(target_os = "macos")]
    if !app
        .webview_windows()
        .values()
        .any(|w| w.is_visible().unwrap_or(false))
    {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let _ = handle.hide();
        });
    }
}

#[tauri::command]
fn reminder_action(app: AppHandle, action: String) -> Result<(), String> {
    match action.as_str() {
        "hide" => {}
        "done" | "skip" => {
            let state = app.state::<AppState>();
            let mut settings = state.settings.lock();
            let mut next = settings.clone();
            roll_reminder_day(&mut next);
            if action == "done" {
                next.reminder_done_today = next.reminder_done_today.saturating_add(1);
            } else {
                next.reminder_skipped_today = next.reminder_skipped_today.saturating_add(1);
            }
            next.reminder_next_index =
                reminder::next_index(next.reminder_next_index, reminder_files(&next).len());
            write_state(&app, &next).map_err(|e| e.to_string())?;
            *settings = next.clone();
            drop(settings);
            if action == "done" {
                track(&app, usage::REMINDER_DONE);
            }
            emit_settings_changed(&app, &next);
            refresh_reminder_today(&app, &next);
        }
        _ => return Err("unknown reminder action".into()),
    }
    dismiss_reminder(app);
    Ok(())
}

fn restart_reminder(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Some(handle) = state.reminder_task.lock().take() {
        handle.abort();
    }
    let st = state.settings.lock().clone();
    if let Some(toggle) = state.reminder_toggle.lock().clone() {
        let _ = toggle.set_checked(!st.reminder_enabled);
    }
    if st.reminder_require_done {
        if let Some(handle) = state.reminder_hide_task.lock().take() {
            handle.abort();
        }
    }
    if !st.reminder_enabled {
        if let Some(handle) = state.reminder_hide_task.lock().take() {
            handle.abort();
        }
        hide_reminder(app);
    } else if !reminder_files(&st).is_empty() {
        let handle = app.clone();
        let interval =
            Duration::from_secs(reminder::clamp_interval_min(st.reminder_interval_min) * 60);
        *state.reminder_task.lock() = Some(async_runtime::spawn(async move {
            reminder::run_every(interval, || present_next_reminder(&handle)).await;
        }));
    }
}

fn present_next_reminder(app: &AppHandle) {
    // Window creation and ordering must happen on the UI thread.
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || present_next_reminder_on_main(&handle));
}

fn present_next_reminder_on_main(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut st = state.settings.lock().clone();
    let files = reminder_files(&st);
    if files.is_empty() {
        return;
    }
    let window = if let Some(window) = app.get_webview_window(REMINDER_WINDOW_LABEL) {
        window
    } else {
        let builder = tauri::WebviewWindowBuilder::new(
            app,
            REMINDER_WINDOW_LABEL,
            WebviewUrl::App("index.html".into()),
        )
        .title("Float Reminder")
        .visible(false)
        .focused(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(true)
        .accept_first_mouse(true)
        .inner_size(420.0, 420.0)
        .center();
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        let builder = builder.transparent(true);
        match builder.build() {
            Ok(window) => {
                wire_window_events(app, &window);
                window
            }
            Err(err) => {
                eprintln!("reminder window: {err}");
                return;
            }
        }
    };
    if let Some(old) = state.reminder_hide_task.lock().take() {
        old.abort();
    }
    let index = st.reminder_next_index % files.len();
    let selection = SelectionState {
        files: files
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        active: index,
    };
    state
        .selections
        .lock()
        .insert(REMINDER_WINDOW_LABEL.to_string(), selection.clone());
    if let Ok((w, h)) = image::image_dimensions(&files[index]) {
        if w > 0 {
            if let Some((width, _)) = logical_outer_size(&window) {
                let _ =
                    window.set_size(tauri::LogicalSize::new(width, width * h as f64 / w as f64));
            }
        }
    }
    apply_active_file(app, &window, &selection);
    #[cfg(target_os = "macos")]
    unsafe {
        use objc2::MainThreadMarker;
        use objc2_app_kit::{NSApplication, NSWindow};
        if let Some(mtm) = MainThreadMarker::new() {
            NSApplication::sharedApplication(mtm).unhideWithoutActivation();
            if let Ok(ptr) = window.ns_window() {
                (&*ptr.cast::<NSWindow>()).orderFrontRegardless();
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window.show();
    }
    if !st.reminder_require_done {
        st.reminder_next_index = reminder::next_index(index, files.len());
        let _ = save_state(app, None, Save::BestEffort(st.clone()));
        emit_settings_changed(app, &st);
        let handle = app.clone();
        let display = reminder::clamp_display_s(st.reminder_display_s, st.reminder_interval_min);
        *state.reminder_hide_task.lock() = Some(async_runtime::spawn(async move {
            sleep(Duration::from_secs(display)).await;
            hide_reminder(&handle);
        }));
    }
}

#[tauri::command]
fn current_active_file(app: AppHandle, window: WebviewWindow) -> Option<ActiveFilePayload> {
    let state = app.state::<AppState>();
    let selections = state.selections.lock();
    let selection = selections.get(window.label())?;
    Some(ActiveFilePayload {
        path: selection.files.get(selection.active).cloned(),
        index: Some(selection.active),
        total: Some(selection.files.len()),
    })
}

#[tauri::command]
async fn choose_reminder_folder(app: AppHandle) -> Result<SettingsPayload, String> {
    let picked = match std::env::var("FLOAT_TEST_REMINDER_FOLDER") {
        Ok(path) => (!path.is_empty()).then_some(path),
        Err(_) => app
            .dialog()
            .file()
            .blocking_pick_folder()
            .and_then(|p| p.into_path().ok())
            .map(|p| p.to_string_lossy().to_string()),
    };
    let state = app.state::<AppState>();
    let mut st = state.settings.lock().clone();
    let was_running = reminders_running(&st);
    if let Some(path) = picked {
        st.reminder_folder = Some(path);
        st.reminder_next_index = 0;
        save_state(&app, None, Save::Settings(st.clone())).map_err(|e| e.to_string())?;
        emit_settings_changed(&app, &st);
        apply_viewer_change(&app, was_running, reminders_running(&st));
        restart_reminder(&app);
    }
    Ok(settings_payload(&st))
}

fn pick_files(app: &AppHandle, parent: Option<&WebviewWindow>) -> Vec<String> {
    let make_picker = || {
        if let Some(win) = parent {
            app.dialog().file().set_parent(win)
        } else {
            app.dialog().file()
        }
    };

    let mut paths = Vec::new();
    if let Some(files) = make_picker().blocking_pick_files() {
        for file in files {
            if let Ok(path) = file.into_path() {
                let path_str = path.to_string_lossy().to_string();
                if is_image_path(&path_str) {
                    paths.push(path_str);
                }
            }
        }
    }

    if paths.is_empty() {
        if let Some(file) = make_picker().blocking_pick_file() {
            if let Ok(path) = file.into_path() {
                let path_str = path.to_string_lossy().to_string();
                if is_image_path(&path_str) {
                    return vec![path_str];
                }
            }
        }
    }

    paths
}

fn pick_and_apply_selection(app: AppHandle, target_label: Option<String>) -> Option<String> {
    // For automation, allow bypassing the native dialog with a predefined path.
    if let Ok(test_path) =
        std::env::var("FLOAT_TEST_PATH").or_else(|_| std::env::var("AOT_TEST_PATH"))
    {
        if !test_path.is_empty() {
            if let Some(win) = viewer_window_for_label(&app, target_label.as_deref())
                .or_else(|| focused_viewer_window(&app))
            {
                show_window(&win);
                let selected = apply_selection(&app, &win, vec![test_path]);
                if selected.is_some() {
                    track(&app, usage::FILE_OPENED);
                }
                return selected;
            }
        } else {
            return None;
        }
    }

    let focus = viewer_window_for_label(&app, target_label.as_deref())
        .or_else(|| focused_viewer_window(&app));
    let parent = focus.as_ref();
    let files = pick_files(&app, parent);
    if files.is_empty() {
        return None;
    }

    if let Some(win) = focus.or_else(|| app.get_webview_window("main")) {
        // Opening a file is an explicit choice: show the viewer even while
        // reminder mode keeps it hidden. Reminders keep running.
        show_window(&win);
        let selected = apply_selection(&app, &win, files);
        if selected.is_some() {
            track(&app, usage::FILE_OPENED);
        }
        selected
    } else {
        None
    }
}

fn next_window_label(app: &AppHandle) -> String {
    let existing: std::collections::HashSet<String> =
        app.webview_windows().keys().cloned().collect();
    if !existing.contains("main") {
        return "main".to_string();
    }
    let mut idx = 1;
    loop {
        let candidate = format!("window-{idx}");
        if !existing.contains(&candidate) {
            return candidate;
        }
        idx += 1;
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .setup(|app| {
            let app_handle = app.handle().clone();

            // Build native menu with platform shortcuts and toggles.
            let file_menu = SubmenuBuilder::new(&app_handle, "File")
                .item(
                    &MenuItemBuilder::with_id("new_window", "New Window")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Cmd+T"
                        } else {
                            "Ctrl+T"
                        })
                        .build(&app_handle)?,
                )
                .item(
                    &MenuItemBuilder::with_id("open", "Open…")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Cmd+O"
                        } else {
                            "Ctrl+O"
                        })
                        .build(&app_handle)?,
                )
                .item(
                    &MenuItemBuilder::with_id("close_window", "Close Window")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Cmd+W"
                        } else {
                            "Ctrl+W"
                        })
                        .build(&app_handle)?,
                )
                .item(
                    &MenuItemBuilder::with_id("open_settings", "Settings…")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Cmd+,"
                        } else {
                            "Ctrl+,"
                        })
                        .build(&app_handle)?,
                )
                .item(
                    &MenuItemBuilder::with_id("reset_cache", "Reset Cache")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Cmd+Shift+Backspace"
                        } else {
                            "Ctrl+Shift+Backspace"
                        })
                        .build(&app_handle)?,
                )
                .item(
                    &MenuItemBuilder::with_id("quit", "Quit")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Cmd+Q"
                        } else {
                            "Ctrl+Q"
                        })
                        .build(&app_handle)?,
                )
                .build()?;

            let mut initial_settings = load_state(&app_handle);
            roll_reminder_day(&mut initial_settings);
            let aspect_toggle =
                CheckMenuItemBuilder::with_id("aspect_lock_toggle", "Lock aspect ratio on resize")
                    .checked(initial_settings.aspect_lock)
                    .build(&app_handle)?;
            let click_through_toggle =
                CheckMenuItemBuilder::with_id("click_through_toggle", "Click-through overlay")
                    .checked(initial_settings.click_through)
                    .accelerator(if cfg!(target_os = "macos") {
                        "Cmd+Shift+X"
                    } else {
                        "Ctrl+Shift+X"
                    })
                    .build(&app_handle)?;
            let slideshow_toggle =
                CheckMenuItemBuilder::with_id("slideshow_toggle", "Slideshow mode")
                    .checked(initial_settings.slideshow_enabled)
                    .accelerator(if cfg!(target_os = "macos") {
                        "Cmd+Shift+S"
                    } else {
                        "Ctrl+Shift+S"
                    })
                    .build(&app_handle)?;
            let view_menu = SubmenuBuilder::new(&app_handle, "View")
                .item(
                    &MenuItemBuilder::with_id("fit_now", "Fit to Image Now")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Cmd+F"
                        } else {
                            "Ctrl+F"
                        })
                        .build(&app_handle)?,
                )
                .item(
                    &MenuItemBuilder::with_id("previous_file", "Previous File")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Alt+Cmd+["
                        } else {
                            "Ctrl+["
                        })
                        .build(&app_handle)?,
                )
                .item(
                    &MenuItemBuilder::with_id("next_file", "Next File")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Alt+Cmd+]"
                        } else {
                            "Ctrl+]"
                        })
                        .build(&app_handle)?,
                )
                .item(&aspect_toggle)
                .item(&click_through_toggle)
                .item(&slideshow_toggle);
            let reminder_toggle =
                CheckMenuItemBuilder::with_id("reminder_pause", "Pause Reminders")
                    .checked(!initial_settings.reminder_enabled)
                    .build(&app_handle)?;
            let reminder_today = MenuItemBuilder::with_id(
                "reminder_today",
                reminder::today_label(
                    initial_settings.reminder_done_today,
                    initial_settings.reminder_skipped_today,
                ),
            )
            .enabled(false)
            .build(&app_handle)?;
            let reminder_menu = SubmenuBuilder::new(&app_handle, "Reminder")
                .item(&reminder_today)
                .item(
                    &MenuItemBuilder::with_id("reminder_now", "Next Reminder Now")
                        .accelerator(if cfg!(target_os = "macos") {
                            "Cmd+Shift+R"
                        } else {
                            "Ctrl+Shift+R"
                        })
                        .build(&app_handle)?,
                )
                .item(&reminder_toggle)
                .build()?;
            let app_menu = MenuBuilder::new(&app_handle)
                .item(&file_menu)
                .item(&view_menu.build()?)
                .item(&reminder_menu)
                .build()?;
            app.set_menu(app_menu)?;
            if let Some(state) = app_handle.try_state::<AppState>() {
                *state.reminder_toggle.lock() = Some(reminder_toggle);
                *state.reminder_today.lock() = Some(reminder_today);
                *state.aspect_toggle.lock() = Some(aspect_toggle.clone());
                *state.click_through_toggle.lock() = Some(click_through_toggle.clone());
                *state.slideshow_toggle.lock() = Some(slideshow_toggle.clone());
            }

            if let Some(state) = app_handle.try_state::<AppState>() {
                let mut settings = initial_settings.clone();
                if settings.install_id.is_none() {
                    settings.install_id = Some(uuid::Uuid::new_v4().to_string());
                }
                let ping = usage::build_ping(
                    &settings,
                    "launch",
                    &app_handle.package_info().version.to_string(),
                );
                if ping.is_some() {
                    settings.usage_last_ping_ms = Some(now_ms());
                }
                write_state(&app_handle, &settings)?;
                *state.settings.lock() = settings;
                if let Some(ping) = ping {
                    usage::send(usage::endpoint(), ping);
                }
                state
                    .window_counter
                    .store(1, std::sync::atomic::Ordering::SeqCst);
            }

            let win = app_handle
                .get_webview_window("main")
                .expect("main window exists");
            apply_initial_window_state(&app_handle, &win);
            wire_window_events(&app_handle, &win);
            if reminders_running(&initial_settings) {
                hide_viewer_windows(&app_handle);
                // Launch activates the app; hand focus back to the previous app.
                #[cfg(target_os = "macos")]
                let _ = app_handle.hide();
            }
            restart_reminder(&app_handle);
            let day_app = app_handle.clone();
            async_runtime::spawn(async move {
                loop {
                    sleep(Duration::from_secs(60)).await;
                    let state = day_app.state::<AppState>();
                    let mut settings = state.settings.lock();
                    let mut next = settings.clone();
                    if roll_reminder_day(&mut next) {
                        if let Err(err) = write_state(&day_app, &next) {
                            eprintln!("reminder day save failed: {err}");
                            continue;
                        }
                        *settings = next.clone();
                        drop(settings);
                        emit_settings_changed(&day_app, &next);
                        refresh_reminder_today(&day_app, &next);
                    }
                }
            });
            let usage_app = app_handle.clone();
            async_runtime::spawn(async move {
                loop {
                    sleep(Duration::from_secs(3600)).await;
                    let state = usage_app.state::<AppState>();
                    let mut settings = state.settings.lock();
                    let now = now_ms();
                    if usage::daily_due(settings.usage_last_ping_ms, now) {
                        if let Some(ping) = usage::build_ping(
                            &settings,
                            "daily",
                            &usage_app.package_info().version.to_string(),
                        ) {
                            settings.usage_last_ping_ms = Some(now);
                            let _ = write_state(&usage_app, &settings);
                            usage::send(usage::endpoint(), ping);
                        }
                    }
                }
            });

            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "reminder_now" => {
                present_next_reminder(app);
                restart_reminder(app);
            }
            "reminder_pause" => {
                let enabled = !app.state::<AppState>().settings.lock().reminder_enabled;
                let update = SettingsUpdate {
                    reminder_enabled: Some(enabled),
                    ..Default::default()
                };
                let _ = set_settings(app.clone(), update);
            }
            "open" => {
                let handle = app.clone();
                let target_label =
                    focused_viewer_window(app).map(|window| window.label().to_string());
                async_runtime::spawn(async move {
                    let _ = pick_and_apply_selection(handle, target_label);
                });
            }
            "new_window" => {
                if let Err(err) = spawn_empty_window(app) {
                    eprintln!("new window failed: {err}");
                }
            }
            "close_window" => {
                if let Some(win) = focused_any_window(app) {
                    let _ = win.close();
                }
            }
            "open_settings" => open_settings_window(app),
            "reset_cache" => {
                if let Err(err) = reset_cache(app) {
                    eprintln!("reset cache failed: {err}");
                }
            }
            "quit" => {
                if let Some(state) = app.try_state::<AppState>() {
                    if let Some(win) = state
                        .last_focused_window
                        .lock()
                        .clone()
                        .and_then(|label| app.get_webview_window(&label))
                    {
                        let _ = save_state(app, Some(&win), Save::ViewerSize);
                    }
                }
                app.exit(0);
            }
            "fit_now" => {
                if let Some(win) = focused_viewer_window(app) {
                    let _ = fit_now(app.clone(), win);
                }
            }
            "previous_file" => {
                if let Some(win) = focused_viewer_window(app) {
                    let _ = navigate_selection(app, &win, -1);
                }
            }
            "next_file" => {
                if let Some(win) = focused_viewer_window(app) {
                    let _ = navigate_selection(app, &win, 1);
                }
            }
            "aspect_lock_toggle" => {
                if let Some(state) = app.try_state::<AppState>() {
                    let mut s = state.settings.lock().clone();
                    let new_state = if let Some(toggle) = state.aspect_toggle.lock().clone() {
                        if let Ok(current) = toggle.is_checked() {
                            current
                        } else {
                            !s.aspect_lock
                        }
                    } else {
                        !s.aspect_lock
                    };
                    s.aspect_lock = new_state;
                    let maybe_viewer = focused_viewer_window(app);
                    let _ = save_state(app, maybe_viewer.as_ref(), Save::BestEffort(s));
                    emit_settings_changed(app, &state.settings.lock().clone());
                }
            }
            "click_through_toggle" => {
                if let Some(state) = app.try_state::<AppState>() {
                    let mut s = state.settings.lock().clone();
                    let new_state = if let Some(toggle) = state.click_through_toggle.lock().clone()
                    {
                        if let Ok(current) = toggle.is_checked() {
                            current
                        } else {
                            !s.click_through
                        }
                    } else {
                        !s.click_through
                    };
                    s.click_through = new_state;
                    apply_click_through_to_all_windows(app, new_state);
                    let maybe_viewer = focused_viewer_window(app);
                    let _ = save_state(app, maybe_viewer.as_ref(), Save::BestEffort(s));
                    emit_settings_changed(app, &state.settings.lock().clone());
                }
            }
            "slideshow_toggle" => {
                if let Some(state) = app.try_state::<AppState>() {
                    let mut s = state.settings.lock().clone();
                    let new_state = if let Some(toggle) = state.slideshow_toggle.lock().clone() {
                        if let Ok(current) = toggle.is_checked() {
                            current
                        } else {
                            !s.slideshow_enabled
                        }
                    } else {
                        !s.slideshow_enabled
                    };
                    let started = !s.slideshow_enabled && new_state;
                    s.slideshow_enabled = new_state;
                    let maybe_viewer = focused_viewer_window(app);
                    let _ = save_state(app, maybe_viewer.as_ref(), Save::BestEffort(s));
                    emit_settings_changed(app, &state.settings.lock().clone());
                    if started {
                        track(app, usage::SLIDESHOW_STARTED);
                    }
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            choose_reminder_folder,
            current_active_file,
            reminder_action,
            dismiss_reminder,
            choose_file,
            current_window_label,
            mark_active_viewer,
            fit_now,
            get_settings,
            ack_usage_notice,
            set_settings,
            load_image_data,
            previous_file,
            next_file
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            // Clicking the Dock icon brings a viewer back, even while a
            // reminder is on screen: the reminder window does not count.
            if let tauri::RunEvent::Reopen { .. } = event {
                if !viewer_windows(app)
                    .iter()
                    .any(|w| w.is_visible().unwrap_or(false))
                {
                    if let Some(window) = app.get_webview_window("main") {
                        show_window(&window);
                    } else {
                        let _ = spawn_empty_window(app);
                    }
                }
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (app, event);
        });
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{
        aspect_locked_size, aspect_ratio_from_dimensions, state_for_save, update_aspect_ratio,
        wrapped_selection_index, PersistedState, Save, WindowSizeUnits,
    };

    #[test]
    fn reminder_save_preserves_the_latest_viewer_size() {
        let initial = PersistedState {
            window_w: Some(640.0),
            window_h: Some(480.0),
            window_size_units: Some(WindowSizeUnits::Physical),
            ..Default::default()
        };
        let mut reminder = initial.clone();
        reminder.reminder_next_index = 1;

        let resized = state_for_save(
            &initial,
            Save::ViewerSize,
            Some((960.5, 600.0, WindowSizeUnits::Logical)),
        );
        let saved = state_for_save(&resized, Save::BestEffort(reminder), None);

        assert_eq!(saved.window_w, Some(960.5));
        assert_eq!(saved.window_h, Some(600.0));
        assert_eq!(saved.window_size_units, Some(WindowSizeUnits::Logical));
        assert_eq!(saved.reminder_next_index, 1);
    }

    #[test]
    fn physical_fallback_and_settings_survive_a_save_without_a_size() {
        let settings = PersistedState {
            reminder_done_today: 2,
            ..Default::default()
        };
        let resized = state_for_save(
            &settings,
            Save::ViewerSize,
            Some((1920.0, 1200.0, WindowSizeUnits::Physical)),
        );
        let saved = state_for_save(&resized, Save::ViewerSize, None);

        assert_eq!(saved.window_w, Some(1920.0));
        assert_eq!(saved.window_h, Some(1200.0));
        assert_eq!(saved.window_size_units, Some(WindowSizeUnits::Physical));
        assert_eq!(saved.reminder_done_today, 2);
    }

    #[test]
    fn unavailable_dimensions_clear_cached_aspect_ratio() {
        let mut ratios = HashMap::from([(String::from("viewer"), 4.0 / 3.0)]);

        update_aspect_ratio(&mut ratios, "viewer", Some((640, 480)));
        assert_eq!(ratios.get("viewer"), Some(&(4.0 / 3.0)));

        update_aspect_ratio(&mut ratios, "viewer", None);
        assert!(!ratios.contains_key("viewer"));
        assert_eq!(aspect_ratio_from_dimensions(Some((640, 0))), None);
    }

    #[test]
    fn aspect_lock_corrects_height_and_keeps_width() {
        // 3:2 image, window forced to 480x480 px by System Events.
        assert_eq!(aspect_locked_size(480, 480, 1.5), Some((480, 320)));
        // Retina: same request arrives as 960x640 physical px and already fits.
        assert_eq!(aspect_locked_size(960, 640, 1.5), None);
    }

    #[test]
    fn aspect_lock_correction_settles_after_one_resize() {
        // Replays the macOS loop: each correction comes back as a new Resized event.
        for &(w, h, ratio) in &[(960, 640, 0.75), (480, 480, 1.5), (1001, 77, 16.0 / 9.0)] {
            let (mut width, mut height) = (w, h);
            let mut corrections = 0;
            while let Some(next) = aspect_locked_size(width, height, ratio) {
                (width, height) = next;
                corrections += 1;
                assert!(corrections <= 1, "resize loop for {w}x{h} at {ratio}");
            }
            assert_eq!(width, w, "the correction must never grow the window");
        }
    }

    #[test]
    fn aspect_lock_ignores_invalid_ratios() {
        assert_eq!(aspect_locked_size(480, 320, 0.0), None);
        assert_eq!(aspect_locked_size(480, 320, f64::NAN), None);
        assert_eq!(aspect_locked_size(0, 320, 1.5), None);
    }

    #[test]
    fn wrapped_selection_moves_forward_and_wraps() {
        assert_eq!(wrapped_selection_index(0, 3, 1), Some(1));
        assert_eq!(wrapped_selection_index(2, 3, 1), Some(0));
    }

    #[test]
    fn wrapped_selection_moves_backward_and_wraps() {
        assert_eq!(wrapped_selection_index(2, 3, -1), Some(1));
        assert_eq!(wrapped_selection_index(0, 3, -1), Some(2));
    }

    #[test]
    fn wrapped_selection_handles_empty_lists() {
        assert_eq!(wrapped_selection_index(0, 0, 1), None);
    }
}
