//! Tauri registration. Compiled only with the `desktop` feature, because it needs
//! the platform webview libraries that a build machine without GTK cannot provide.

use tauri::{Manager, State};
use crate::commands;
use crate::dto::{
    AccountDto, AppInfo, CreateInstanceRequest, InstallReportDto, InstanceDto, InstalledModDto,
    LaunchReportDto, ModSearchRequest, ModSearchResult, ModUpdateDto, VersionDto,
};
use crate::state::AppState;

type R<T> = Result<T, String>;

fn map<T>(r: vcore::Result<T>) -> R<T> { r.map_err(|e| e.to_string()) }

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> AppInfo { commands::app_info(&state) }

#[tauri::command]
pub fn list_versions(state: State<'_, AppState>) -> R<Vec<VersionDto>> { map(commands::list_versions(&state)) }

#[tauri::command]
pub fn list_instances(state: State<'_, AppState>) -> R<Vec<InstanceDto>> { map(commands::list_instances(&state)) }

#[tauri::command]
pub fn create_instance(state: State<'_, AppState>, req: CreateInstanceRequest) -> R<InstanceDto> {
    map(commands::create_instance(&state, req))
}

#[tauri::command]
pub fn delete_instance(state: State<'_, AppState>, id: String) -> R<()> {
    map(commands::delete_instance(&state, &id))
}

#[tauri::command]
pub fn create_offline_account(state: State<'_, AppState>, username: String) -> R<AccountDto> {
    map(commands::create_offline_account(&state, &username))
}

#[tauri::command]
pub fn plan_launch(state: State<'_, AppState>, id: String) -> R<LaunchReportDto> {
    map(commands::plan_launch(&state, &id))
}

#[tauri::command]
pub fn launch_instance(state: State<'_, AppState>, id: String) -> R<LaunchReportDto> {
    map(commands::launch_instance(&state, &id))
}

#[tauri::command]
pub fn current_account(state: State<'_, AppState>) -> R<Option<AccountDto>> {
    map(commands::current_account(&state))
}

#[tauri::command]
pub fn set_instance_version(state: State<'_, AppState>, instanceId: String, version: String) -> R<()> {
    map(commands::set_instance_version(&state, &instanceId, &version))
}

#[tauri::command]
pub fn active_instance(state: State<'_, AppState>) -> R<Option<InstanceDto>> {
    map(commands::active_instance(&state))
}

#[tauri::command]
pub fn set_active_instance(state: State<'_, AppState>, id: String) -> R<InstanceDto> {
    map(commands::set_active_instance(&state, &id))
}

#[tauri::command]
pub fn mods_search(state: State<'_, AppState>, req: ModSearchRequest) -> R<ModSearchResult> {
    map(commands::mods_search(&state, req))
}

#[tauri::command]
pub fn mods_install(state: State<'_, AppState>, projectId: String) -> R<InstallReportDto> {
    map(commands::mods_install(&state, &projectId))
}

#[tauri::command]
pub fn mods_installed(state: State<'_, AppState>) -> R<Vec<InstalledModDto>> {
    map(commands::mods_installed(&state))
}

#[tauri::command]
pub fn mods_uninstall(state: State<'_, AppState>, fileName: String) -> R<()> {
    map(commands::mods_uninstall(&state, &fileName))
}

#[tauri::command]
pub fn mods_set_enabled(state: State<'_, AppState>, fileName: String, enabled: bool) -> R<()> {
    map(commands::mods_set_enabled(&state, &fileName, enabled))
}

#[tauri::command]
pub fn mods_updates(state: State<'_, AppState>) -> R<Vec<ModUpdateDto>> {
    map(commands::mods_updates(&state))
}

#[tauri::command]
pub fn mods_import_jar(state: State<'_, AppState>, path: String) -> R<InstalledModDto> {
    map(commands::mods_import_jar(&state, &path))
}

#[tauri::command]
pub fn mods_import_jar_bytes(state: State<'_, AppState>, fileName: String, bytes: Vec<u8>) -> R<InstalledModDto> {
    map(commands::mods_import_jar_bytes(&state, &fileName, &bytes))
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let paths = vcore::paths::Paths::resolve()?;
            let state = AppState::new(paths)?;
            app.manage(state);

            // Fit the window to the screen it opens on. The design size is 1440x810,
            // which is taller than a 1366x768 laptop once the taskbar is showing, so
            // clamp to the monitor and keep a margin for the taskbar and window chrome.
            if let Some(win) = app.get_webview_window("main") {
                if let Ok(Some(monitor)) = win.current_monitor() {
                    let scale = monitor.scale_factor();
                    let screen_w = monitor.size().width as f64 / scale;
                    let screen_h = monitor.size().height as f64 / scale;
                    let width = screen_w.min(1440.0).max(1024.0);
                    let height = (screen_h - 80.0).min(810.0).max(576.0);
                    let _ = win.set_size(tauri::LogicalSize::new(width, height));
                    let _ = win.center();
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            list_versions,
            list_instances,
            create_instance,
            delete_instance,
            create_offline_account,
            current_account,
            set_instance_version,
            plan_launch,
            launch_instance,
            active_instance,
            set_active_instance,
            mods_search,
            mods_install,
            mods_installed,
            mods_uninstall,
            mods_set_enabled,
            mods_updates,
            mods_import_jar,
            mods_import_jar_bytes
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Vertex");
}
