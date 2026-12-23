pub mod android_bridge;
mod commands;
#[cfg_attr(not(windows), allow(dead_code))]
mod dns_restore;
pub mod net_teardown;
pub mod process;
mod service;
mod tray;
#[cfg(windows)]
mod uninstall;

use service::Engine;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Before anything that opens a window or writes driver files.
    #[cfg(windows)]
    if let Some(code) = uninstall::run_if_requested() {
        std::process::exit(code);
    }

    std::panic::set_hook(Box::new(|info| {
        let msg = format!("PANIC: {info}\n");
        let _ = std::fs::write("panic.log", &msg);
    }));

    #[cfg(target_os = "android")]
    anticore_core::proxy::set_socket_protector(|fd| {
        crate::android_bridge::protect_socket(fd)
    });

    {
        static DOH_AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
        anticore_core::proxy::set_doh_resolver(|query| {
            let agent = DOH_AGENT.get_or_init(|| {
                ureq::AgentBuilder::new()
                    .timeout_connect(std::time::Duration::from_millis(1200))
                    .timeout_read(std::time::Duration::from_millis(1200))
                    .build()
            });
            for endpoint in ["https://1.1.1.1/dns-query", "https://8.8.8.8/dns-query"] {
                if let Ok(resp) = agent
                    .post(endpoint)
                    .set("Content-Type", "application/dns-message")
                    .set("Accept", "application/dns-message")
                    .send_bytes(query)
                {
                    if resp.status() == 200 {
                        use std::io::Read;
                        let mut body = Vec::with_capacity(512);
                        if resp.into_reader().take(4096).read_to_end(&mut body).is_ok()
                            && body.len() >= 12
                        {
                            return Some(body);
                        }
                    }
                }
            }
            None
        });
    }

    // Taşınabilir tek dosya modu: sürücü ve DLL dosyalarını başlatma anında sağla
    commands::ensure_windivert_files(None);

    // Windows altında yönetici hakları zorunluluğu: uygulama standart
    // kullanıcı olarak başlatıldıysa kendini UAC ile otomatik yükseltir.
    #[cfg(windows)]
    if !commands::is_running_as_admin() {
        let args: Vec<String> = std::env::args().collect();
        if !args.iter().any(|a| a == "--no-elevate") {
            if let Ok(exe) = std::env::current_exe() {
                let exe_str = exe.to_string_lossy().replace('\'', "''");
                let forwarded_args: Vec<String> = args
                    .iter()
                    .skip(1)
                    .map(|a| format!("'{}'", a.replace('\'', "''")))
                    .collect();
                let arg_list = if forwarded_args.is_empty() {
                    String::new()
                } else {
                    format!("-ArgumentList @({})", forwarded_args.join(", "))
                };
                let script = format!(
                    "try {{ Start-Process -FilePath '{}' {} -Verb RunAs -ErrorAction Stop }} catch {{ exit 1 }}",
                    exe_str, arg_list
                );
                let status = std::process::Command::new("powershell")
                    .args(["-NoProfile", "-NonInteractive", "-Command", &script])
                    .status();
                if let Ok(st) = status {
                    if st.success() {
                        // Yeni yönetici örneği tetiklendi; mevcut standart örneği sonlandır.
                        std::process::exit(0);
                    }
                }
            }
        }
    }

    // macOS altında GUI süreci (Tauri/WebKit/Cocoa) standart kullanıcı olarak çalışır;
    // WindowServer ve WebKit kısıtları nedeniyle GUI asla root olarak başlatılmamalıdır.
    // Ağ motoru (utun/pfctl), arayüzden parolasız sudo (-n) ile bağımsız alt süreç olarak yönetilir.

    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default()
        .manage(Engine::new())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init());

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        builder = builder
            .plugin(tauri_plugin_process::init())
            .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            use tauri::Manager;
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }));
    }

    if let Err(e) = builder
        .setup(|app| {
            use tauri::Manager;
            // Güncelleme indir/kur/yeniden başlat akışını yönetir; sürüm
            // kontrolü ve bildirim katmanı hâlâ `commands::check_update`.
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;
            tray::setup(app)?;
            let args: Vec<String> = std::env::args().collect();
            let start_hidden = args.iter().any(|a| a == "--hidden" || a == "--minimized" || a == "-m");
            let tray_settings = tray::get_tray_settings(app.handle());

            if let Some(window) = app.get_webview_window("main") {
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                {
                    let _ = window.set_always_on_top(tray_settings.always_on_top);
                    let window_for_close = window.clone();
                    window.on_window_event(move |event| {
                        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                            tray::handle_close_request(&window_for_close, api);
                        }
                    });
                    if !start_hidden {
                        let _ = window.show();
                        let _ = window.set_focus();
                    } else {
                        let _ = window.hide();
                    }
                }
                #[cfg(any(target_os = "android", target_os = "ios"))]
                {
                    let _ = (start_hidden, tray_settings, window);
                }
            }
            if let Some(panel) = app.get_webview_window("quick-panel") {
                let panel_clone = panel.clone();
                panel.on_window_event(move |event| {
                    if let tauri::WindowEvent::Focused(false) = event {
                        let _ = panel_clone.hide();
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::list_profiles,
            commands::save_profile,
            commands::delete_profile,
            commands::get_blacklist,
            commands::add_site,
            commands::add_sites,
            commands::remove_site,
            commands::resolve_domain,
            commands::export_sites_to_file,
            commands::start_engine,
            commands::stop_engine,
            commands::check_is_admin,
            commands::restart_as_admin,
            commands::probe_target,
            commands::get_dns_servers,
            commands::check_dns_health,
            commands::auto_fix_dns,
            commands::apply_secure_dns,
            commands::reset_dns,
            commands::get_engine_config,
            commands::set_engine_config,
            commands::get_setup_status,
            commands::install_service,
            commands::uninstall_service,
            commands::detached_start,
            commands::detached_stop,
            commands::check_compatibility,
            commands::repair_driver_files,
            commands::auto_discover_profile,
            commands::cleanup_legacy_services,
            commands::get_startup_enabled,
            commands::set_startup_enabled,
            commands::apply_doh_registry,
            commands::reset_doh_registry,
            commands::dns_leak_test,
            commands::repair_discord_updates,
            commands::clear_discord_cache,
            commands::flush_dns_and_renew_adapters,
            commands::reset_network_stack,
            commands::get_adapter_dns_info,
            commands::get_log_file,
            commands::clear_log_file,
            commands::export_log_to_file,
            commands::export_profiles_to_file,
            commands::import_profiles_from_file,
            commands::scan_legacy_services,
            commands::get_doh_status,
            commands::factory_reset,
            commands::purge_system,
            commands::check_update,
            commands::install_update_direct,
            commands::send_system_notification,
            commands::test_update_notification,
            commands::fetch_community_blacklist,
            commands::sync_default_blacklist,
            commands::get_app_version,
            commands::open_browser_url,
            commands::window_close,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_is_maximized,
            commands::show_main_window,
            commands::hide_quick_panel,
            commands::prepare_for_update,
            commands::exit_app,
            commands::get_system_hostname,
            commands::get_machine_id,
            commands::get_system_telemetry_hardware,
            commands::get_system_network_topology,
            commands::send_telemetry_beacon,
            commands::drain_captured_domains,
            commands::get_failed_connections,
            commands::clear_failed_connections,
            commands::get_passthrough_domains,
            commands::add_passthrough_domain,
            commands::remove_passthrough_domain,
            tray::get_tray_minimize,
            tray::set_tray_minimize,
            tray::get_show_tray_icon,
            tray::set_show_tray_icon,
            tray::get_always_on_top,
            tray::set_always_on_top,
        ])
        .run(tauri::generate_context!())
    {
        let msg = format!("TAURI HATA: {e:?}\n");
        let _ = std::fs::write("tauri_error.log", &msg);
    }
}
