mod api_gateway;
mod app_state;
mod codex_install;
mod detection;
mod models;
mod overlay;
mod prime;
mod pricing;
mod quota;
mod statusline;
mod store;
mod sysload;
mod tools;
mod tray;
mod updater;
mod usage;
mod wake;

use app_state::ManagedState;
use models::{
    AddAccountInput, AddApiAccountInput, ApiUsageReport, AppSnapshot, CreateApiGatewayKeyInput,
    CreateApiGatewayKeyResult, CreateVirtualApiAccountInput, DeleteApiGatewayComboInput,
    DeleteApiGatewayKeyInput, DetectionReport, OverlayRect, OverlaySettings, PrimeNowInput,
    RenameAccountInput, SaveApiGatewayComboInput, SetAccountHiddenInput, SetApiGatewayAccountInput,
    SetLauncherInput, SetToolSetupInput, SetWeeklyLockInput, StartApiGatewayInput,
    SwitchAccountInput, ToolId, UsageReport,
};
use tauri::{Emitter, Manager, State};

#[tauri::command]
fn update_status(app: tauri::AppHandle) -> updater::UpdateState {
    updater::status(&app)
}

#[tauri::command]
async fn update_check(app: tauri::AppHandle) -> updater::UpdateState {
    updater::check(&app).await
}

#[tauri::command]
async fn update_install(app: tauri::AppHandle) -> Result<(), String> {
    updater::install(&app).await
}

#[tauri::command]
fn update_seen(app: tauri::AppHandle) -> updater::UpdateState {
    updater::seen(&app)
}

#[tauri::command]
fn load_snapshot(state: State<'_, ManagedState>) -> Result<AppSnapshot, String> {
    // App just opened: update accounts that finished logging in while it was closed.
    let _ = state.recheck_pending_logins();
    state.snapshot().map_err(display_error)
}

#[tauri::command]
async fn refresh_tool(
    app: tauri::AppHandle,
    tool_id: ToolId,
    // true = somebody pressed refresh; absent/false = automatic (focus, timers), which reuses
    // recently read numbers instead of asking the provider again.
    force: Option<bool>,
) -> Result<AppSnapshot, String> {
    let app2 = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let state = app2.state::<ManagedState>();
        if force.unwrap_or(false) {
            state.refresh_tool(tool_id, Some(&app2))
        } else {
            state.refresh_tool_auto(tool_id, Some(&app2))
        }
        .map_err(display_error)
    })
    .await
    .map_err(|e| e.to_string())?;
    tray::rebuild(&app);
    result
}

#[tauri::command]
async fn refresh_account(
    app: tauri::AppHandle,
    tool_id: ToolId,
    account_id: String,
) -> Result<AppSnapshot, String> {
    let app2 = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        app2.state::<ManagedState>()
            .refresh_single_account(&tool_id, &account_id, Some(&app2))
            .map_err(display_error)
    })
    .await
    .map_err(|e| e.to_string())?;
    tray::rebuild(&app);
    result
}

#[tauri::command]
fn add_account(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    input: AddAccountInput,
) -> Result<AppSnapshot, String> {
    let snapshot = state.add_account(&app, input).map_err(display_error)?;
    tray::rebuild(&app);
    Ok(snapshot)
}

#[tauri::command]
fn add_api_account(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    input: AddApiAccountInput,
) -> Result<AppSnapshot, String> {
    let snapshot = state.add_api_account(input).map_err(display_error)?;
    tray::rebuild(&app);
    Ok(snapshot)
}

/// List the gateway's models (`{base_url}/models`) so the Add dialog can offer a default model +
/// mapping targets. Stateless — just proxies the HTTP call.
#[tauri::command]
fn fetch_gateway_models(base_url: String, api_key: String) -> Result<Vec<String>, String> {
    tools::fetch_gateway_models(&base_url, &api_key).map_err(display_error)
}

#[tauri::command]
fn rename_account(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    input: RenameAccountInput,
) -> Result<AppSnapshot, String> {
    let snapshot = state.rename_account(input).map_err(display_error)?;
    tray::rebuild(&app);
    Ok(snapshot)
}

#[tauri::command]
fn switch_account(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    input: SwitchAccountInput,
) -> Result<AppSnapshot, String> {
    let snapshot = state.switch_account(input).map_err(display_error)?;
    tray::rebuild(&app);
    Ok(snapshot)
}

#[tauri::command]
fn set_launcher(
    state: State<'_, ManagedState>,
    input: SetLauncherInput,
) -> Result<AppSnapshot, String> {
    state.set_launcher(input).map_err(display_error)
}

#[tauri::command]
fn set_account_hidden(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    input: SetAccountHiddenInput,
) -> Result<AppSnapshot, String> {
    let snapshot = state.set_account_hidden(input).map_err(display_error)?;
    tray::rebuild(&app);
    Ok(snapshot)
}

#[tauri::command]
fn set_weekly_lock(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    input: SetWeeklyLockInput,
) -> Result<AppSnapshot, String> {
    let snapshot = state.set_weekly_lock(input).map_err(display_error)?;
    tray::rebuild(&app);
    Ok(snapshot)
}

#[tauri::command]
fn delete_account(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    tool_id: ToolId,
    account_id: String,
) -> Result<AppSnapshot, String> {
    let snapshot = state
        .delete_account(tool_id, account_id)
        .map_err(display_error)?;
    tray::rebuild(&app);
    Ok(snapshot)
}

#[tauri::command]
fn accept_disclaimer(state: State<'_, ManagedState>) -> Result<AppSnapshot, String> {
    state.accept_disclaimer().map_err(display_error)
}

#[tauri::command]
fn antigravity_new_login(state: State<'_, ManagedState>) -> Result<AppSnapshot, String> {
    state.antigravity_new_login().map_err(display_error)
}

#[tauri::command]
fn set_auto_switch(
    state: State<'_, ManagedState>,
    enabled: bool,
    threshold: f64,
) -> Result<AppSnapshot, String> {
    state
        .set_auto_switch(enabled, threshold)
        .map_err(display_error)
}

#[tauri::command]
fn set_auto_switch_setting(
    state: State<'_, ManagedState>,
    tool_id: ToolId,
    enabled: bool,
    threshold: f64,
) -> Result<AppSnapshot, String> {
    state
        .set_auto_switch_setting(tool_id, enabled, threshold)
        .map_err(display_error)
}

/// On-demand "Prime ngay": open a fresh 5h window for one account right now. Runs on a blocking
/// worker (the prime can take tens of seconds) and returns a short status message for a UI toast.
#[tauri::command]
async fn prime_now(
    app: tauri::AppHandle,
    input: PrimeNowInput,
) -> Result<models::PrimeNowResult, String> {
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        app2.state::<ManagedState>()
            .prime_now(input.tool_id, input.account_id, Some(&app2))
            .map_err(display_error)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// On-demand "Làm mới token": renew a Claude account's expired OAuth token so its quota reads again.
/// Runs on a blocking worker (the refresh-token grant is a network call) and returns a status
/// message for a UI toast.
#[tauri::command]
async fn refresh_token_now(
    app: tauri::AppHandle,
    input: PrimeNowInput,
) -> Result<models::PrimeNowResult, String> {
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        app2.state::<ManagedState>()
            .refresh_token_now(input.tool_id, input.account_id, Some(&app2))
            .map_err(display_error)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// List leftover profile directories from deleted accounts (read-only; surfaces size + in-use).
#[tauri::command]
fn list_orphan_account_dirs(
    state: State<'_, ManagedState>,
) -> Result<Vec<models::OrphanAccountDir>, String> {
    state.list_orphan_account_dirs().map_err(display_error)
}

/// Delete one orphan profile directory the user picked in "Clean up old account data".
/// Identified by directory name (the former account id), never a full path.
#[tauri::command]
fn delete_orphan_account_dir(
    state: State<'_, ManagedState>,
    tool_id: ToolId,
    id: String,
) -> Result<(), String> {
    state
        .delete_orphan_account_dir(tool_id, id)
        .map_err(display_error)
}

/// Whether leftover auto-prime LaunchDaemons (from the removed auto session feature) are still
/// installed on this Mac — the UI offers a one-tap cleanup when true.
#[tauri::command]
fn claude_statusline_status(state: State<'_, ManagedState>) -> bool {
    state.claude_statusline_enabled()
}

/// Turn the statusline quota feed on/off: running Claude Code sessions save the quota numbers they
/// already have, so the app reads a file instead of calling the usage endpoint.
#[tauri::command]
fn set_claude_statusline(state: State<'_, ManagedState>, enabled: bool) -> Result<bool, String> {
    state.set_claude_statusline(enabled).map_err(display_error)
}

#[tauri::command]
fn wake_helper_status() -> bool {
    wake::legacy_daemons_installed()
}

/// Remove every leftover auto-prime LaunchDaemon (one admin prompt). Returns the resulting
/// installed state (false = clean).
#[tauri::command]
fn uninstall_wake_helper() -> Result<bool, String> {
    wake::uninstall_legacy_daemons().map_err(|e| e.to_string())?;
    Ok(wake::legacy_daemons_installed())
}

#[tauri::command]
fn open_auto_prime_log(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let path = app.state::<ManagedState>().store.auto_prime_log_path();
    // Ensure the file exists so the OS has something to open.
    if !path.exists() {
        let _ = std::fs::write(&path, "");
    }
    app.opener()
        .open_path(path.to_string_lossy().to_string(), None::<String>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_auto_prime_log_folder(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let path = app.state::<ManagedState>().store.auto_prime_log_path();
    if !path.exists() {
        let _ = std::fs::write(&path, "");
    }
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_tool_setup(state: State<'_, ManagedState>, tool_id: ToolId) -> DetectionReport {
    state.detect_tool_setup(tool_id)
}

#[tauri::command]
fn validate_tool_setup(
    state: State<'_, ManagedState>,
    input: SetToolSetupInput,
) -> DetectionReport {
    state.validate_tool_setup(input)
}

#[tauri::command]
fn set_tool_setup(
    state: State<'_, ManagedState>,
    input: SetToolSetupInput,
) -> Result<AppSnapshot, String> {
    state.set_tool_setup(input).map_err(display_error)
}

/// Install the Codex CLI on this machine (the Codex tab's button while there is none). Progress goes
/// out as `codex-install-progress` events; resolves when it is installed or has failed.
#[tauri::command]
async fn install_codex(app: tauri::AppHandle) -> Result<AppSnapshot, String> {
    let app2 = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        app2.state::<ManagedState>()
            .install_codex(|progress| {
                let _ = app2.emit(codex_install::EVENT, progress);
            })
            .map_err(display_error)
    })
    .await
    .map_err(|e| e.to_string())?;
    tray::rebuild(&app);
    result
}

/// Token usage + cost report for the Usage tab (Claude + Codex, aggregated per tool).
/// `range_days` limits the totals to the last N local days (0 = all time).
#[tauri::command]
async fn get_usage(app: tauri::AppHandle, range_days: u32) -> Result<UsageReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<ManagedState>().usage_report(range_days)
    })
    .await
    .map_err(|error| error.to_string())
}

#[tauri::command]
fn get_api_usage(state: State<'_, ManagedState>) -> ApiUsageReport {
    state.api_usage_report()
}

#[tauri::command]
async fn start_api_gateway(
    app: tauri::AppHandle,
    input: StartApiGatewayInput,
) -> Result<AppSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<ManagedState>()
            .start_api_gateway(input)
            .map_err(display_error)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn stop_api_gateway(state: State<'_, ManagedState>) -> Result<AppSnapshot, String> {
    state.stop_api_gateway().map_err(display_error)
}

#[tauri::command]
fn create_api_gateway_key(
    state: State<'_, ManagedState>,
    input: CreateApiGatewayKeyInput,
) -> Result<CreateApiGatewayKeyResult, String> {
    state.create_api_gateway_key(input).map_err(display_error)
}

#[tauri::command]
fn delete_api_gateway_key(
    state: State<'_, ManagedState>,
    input: DeleteApiGatewayKeyInput,
) -> Result<AppSnapshot, String> {
    state.delete_api_gateway_key(input).map_err(display_error)
}

#[tauri::command]
fn reveal_api_gateway_key(
    state: State<'_, ManagedState>,
    key_id: String,
) -> Result<String, String> {
    state.reveal_api_gateway_key(key_id).map_err(display_error)
}

#[tauri::command]
fn save_api_gateway_combo(
    state: State<'_, ManagedState>,
    input: SaveApiGatewayComboInput,
) -> Result<AppSnapshot, String> {
    state.save_api_gateway_combo(input).map_err(display_error)
}

#[tauri::command]
fn delete_api_gateway_combo(
    state: State<'_, ManagedState>,
    input: DeleteApiGatewayComboInput,
) -> Result<AppSnapshot, String> {
    state.delete_api_gateway_combo(input).map_err(display_error)
}

#[tauri::command]
fn set_api_gateway_account(
    state: State<'_, ManagedState>,
    input: SetApiGatewayAccountInput,
) -> Result<AppSnapshot, String> {
    state.set_api_gateway_account(input).map_err(display_error)
}

#[tauri::command]
async fn refresh_api_gateway_models(
    app: tauri::AppHandle,
) -> Result<AppSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<ManagedState>()
            .refresh_api_gateway_models()
            .map_err(display_error)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn create_virtual_api_account(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    input: CreateVirtualApiAccountInput,
) -> Result<AppSnapshot, String> {
    let snapshot = state
        .create_virtual_api_account(input)
        .map_err(display_error)?;
    tray::rebuild(&app);
    Ok(snapshot)
}

/// Snapshot without the pending-login recheck `load_snapshot` does — used by the overlay window,
/// which polls often and only needs the cached account/quota state.
#[tauri::command]
fn get_snapshot(state: State<'_, ManagedState>) -> Result<AppSnapshot, String> {
    state.snapshot().map_err(display_error)
}

/// CPU / RAM / heaviest app for the overlay footer. Off the main thread: walking every process
/// takes a few milliseconds.
#[tauri::command]
async fn get_system_load() -> Result<sysload::SystemLoad, String> {
    tauri::async_runtime::spawn_blocking(sysload::read)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn get_overlay_settings(state: State<'_, ManagedState>) -> Result<OverlaySettings, String> {
    state.overlay_settings().map_err(display_error)
}

/// Save the overlay settings and apply them right away (open/close the window, click-through),
/// then broadcast them so an already-open overlay re-renders without a reload.
#[tauri::command]
fn set_overlay_settings(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    input: OverlaySettings,
) -> Result<OverlaySettings, String> {
    let saved = state.save_overlay_settings(input).map_err(display_error)?;
    overlay::apply(&app, &saved);
    Ok(saved)
}

/// Show/hide the overlay window (tray item, Settings switch, overlay's own ✕).
#[tauri::command]
fn set_overlay_enabled(
    app: tauri::AppHandle,
    state: State<'_, ManagedState>,
    enabled: bool,
) -> Result<OverlaySettings, String> {
    let saved = state.set_overlay_enabled(enabled).map_err(display_error)?;
    overlay::apply(&app, &saved);
    tray::rebuild(&app);
    Ok(saved)
}

/// CLIs whose quota the background poller refreshes. Antigravity is excluded: its quota can only
/// be read while the IDE is open, via a local language server.
const POLLED_TOOLS: [ToolId; 4] = [
    ToolId::Claude,
    ToolId::Codex,
    ToolId::Cursor,
    ToolId::Opencode,
];

pub fn run() {
    // Legacy stub: older versions installed a LaunchDaemon that launches this binary with
    // `--prime-headless` every 60 seconds. The auto session prime feature is removed, but until
    // the user runs the daemon cleanup (Settings) that daemon may still fire — exit immediately
    // instead of falling through to the GUI (which would pop the main window once a minute via
    // the single-instance plugin).
    if std::env::args().any(|a| a == "--prime-headless") {
        eprintln!("[prime-headless] auto session prime đã bị gỡ khỏi app; hãy mở app → Settings → gỡ daemon cũ.");
        return;
    }

    let state = ManagedState::new().expect("failed to initialize app state");
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            load_snapshot,
            get_snapshot,
            get_system_load,
            get_overlay_settings,
            set_overlay_settings,
            set_overlay_enabled,
            refresh_tool,
            refresh_account,
            claude_statusline_status,
            set_claude_statusline,
            add_account,
            add_api_account,
            fetch_gateway_models,
            rename_account,
            switch_account,
            set_launcher,
            set_account_hidden,
            set_weekly_lock,
            delete_account,
            accept_disclaimer,
            antigravity_new_login,
            set_auto_switch,
            set_auto_switch_setting,
            prime_now,
            refresh_token_now,
            list_orphan_account_dirs,
            delete_orphan_account_dir,
            open_auto_prime_log,
            open_auto_prime_log_folder,
            wake_helper_status,
            uninstall_wake_helper,
            detect_tool_setup,
            validate_tool_setup,
            set_tool_setup,
            install_codex,
            get_usage,
            get_api_usage,
            start_api_gateway,
            stop_api_gateway,
            create_api_gateway_key,
            delete_api_gateway_key,
            reveal_api_gateway_key,
            save_api_gateway_combo,
            delete_api_gateway_combo,
            set_api_gateway_account,
            refresh_api_gateway_models,
            create_virtual_api_account,
            update_status,
            update_check,
            update_install,
            update_seen
        ])
        .setup(|app| {
            // Menu-bar (tray) icon for quick account switching without opening the window.
            tray::create(app.handle())?;

            // In-app updates: first check shortly after start, then every few hours.
            updater::init(app.handle());

            // Reopen the floating quota overlay if it was left on last time. Going through
            // `apply` (not `show`) also restores click-through and starts the pointer watcher.
            if let Ok(settings) = app.state::<ManagedState>().overlay_settings() {
                if settings.enabled {
                    overlay::apply(app.handle(), &settings);
                }
            }

            app.state::<ManagedState>().heal_claude_statusline();

            // First quota read for every CLI, off the startup path so a slow network can't
            // delay the window appearing.
            let warm_handle = app.handle().clone();
            std::thread::spawn(move || {
                let state = warm_handle.state::<ManagedState>();
                let mut latest = None;
                for tool_id in POLLED_TOOLS {
                    if let Ok(snapshot) = state.refresh_tool_auto(tool_id, Some(&warm_handle)) {
                        latest = Some(snapshot);
                    }
                }
                if let Some(snapshot) = latest {
                    let _ = warm_handle.emit("snapshot-changed", snapshot);
                }
                tray::rebuild(&warm_handle);
            });

            // Background poller: periodically refresh quota + auto-switch if enabled.
            // Tick every 5 minutes (Claude's quota endpoint is rate-limited hard; the 5h/weekly
            // quota changes slowly). A tick is not a request per account: `refresh_tool_auto`
            // skips expired tokens and reads idle accounts only every 2nd–4th tick.
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(300));
                let state = handle.state::<ManagedState>();
                let mut latest = None;
                for tool_id in POLLED_TOOLS {
                    if let Ok(snapshot) = state.refresh_tool_auto(tool_id, Some(&handle)) {
                        latest = Some(snapshot);
                    }
                }
                // Push the fresh quota to every open window (main + overlay).
                if let Some(snapshot) = latest {
                    let _ = handle.emit("snapshot-changed", snapshot);
                }
                // Keep the token-usage cache warm and nudge any open Usage tab to refetch
                // (with whatever range the user has selected).
                let _ = state.usage_report(0);
                let _ = handle.emit("usage-changed", ());
                // Refresh the tray menu's quota %/checkmarks with the new snapshot.
                tray::rebuild(&handle);
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            // Close (✕) hides the main window to the tray instead of quitting — the poller and
            // tray stay alive so quick-switch keeps working. Quit is via the tray menu.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }

            if window.label() != overlay::LABEL {
                return;
            }
            // Remember where the user dragged/resized the overlay to, in logical pixels so the
            // saved rect means the same thing on a Retina and a non-Retina screen.
            let state = window.state::<ManagedState>();
            let scale = window.scale_factor().unwrap_or(1.0);
            match event {
                tauri::WindowEvent::Moved(position) => {
                    if let Ok(current) = state.overlay_settings() {
                        let logical = position.to_logical::<f64>(scale);
                        let _ = state.set_overlay_rect(OverlayRect {
                            x: logical.x,
                            y: logical.y,
                            ..current.rect
                        });
                    }
                }
                tauri::WindowEvent::Resized(size) => {
                    if let Ok(current) = state.overlay_settings() {
                        let logical = size.to_logical::<f64>(scale);
                        let _ = state.set_overlay_rect(OverlayRect {
                            width: logical.width,
                            height: logical.height,
                            ..current.rect
                        });
                    }
                }
                // Closed by the user (⌘W / the overlay's own ✕): remember it as off so the next
                // launch doesn't bring it back unasked. Quitting the app destroys the window
                // without a CloseRequested, so the setting survives a normal quit.
                tauri::WindowEvent::CloseRequested { .. } => {
                    let _ = state.set_overlay_enabled(false);
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                let state = app.state::<ManagedState>();
                let _ = state.stop_api_gateway();
            }
            // Clicking the Dock icon while the window is hidden (closed to tray) reopens it.
            if let tauri::RunEvent::Reopen { .. } = event {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        });
}

fn display_error(error: anyhow::Error) -> String {
    let text = error.to_string();
    if text.contains("Failed to switch account") {
        "Failed to switch account — kept the previous account".to_string()
    } else if text.contains("Login not completed") {
        "Login not completed, account not added".to_string()
    } else if text.contains("No login") {
        "No login found for this tool".to_string()
    } else {
        text
    }
}
