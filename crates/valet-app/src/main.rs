//! The Valet launcher application: a Tauri panel around the `valet-core`
//! engine (ADR-0008, `docs/design.md` §7).

#[cfg(target_os = "macos")]
mod clipboard;
mod engine;
mod hotkeys;
mod icons;
mod input;
mod panel;
mod previews;
#[cfg(target_os = "macos")]
mod status;
mod watch;

use tauri::{Manager, RunEvent, WindowEvent};

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .register_asynchronous_uri_scheme_protocol(icons::SCHEME, |_ctx, request, responder| {
            icons::respond(&request, responder);
        })
        .register_asynchronous_uri_scheme_protocol(previews::SCHEME, |_ctx, request, responder| {
            previews::respond(&request, responder);
        })
        .invoke_handler(tauri::generate_handler![input::input, input::view])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let handle = app.handle().clone();
            let state = engine::AppState::start(&handle);
            app.manage(state);
            if let Some(window) = app.get_webview_window(panel::LABEL) {
                #[cfg(target_os = "macos")]
                if let Err(err) = valet_platform::panel::configure(&window) {
                    eprintln!("valet: {err}");
                }
                let handle = handle.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event {
                        panel::close(&handle);
                    }
                });
            }
            hotkeys::register(&handle);
            // Show the welcome notice on first launch. Development aid: show the
            // panel at startup to check the frontend.
            let first_launch = app.state::<engine::AppState>().first_launch;
            if first_launch
                || (cfg!(debug_assertions) && std::env::var_os("VALET_SHOW_ON_START").is_some())
            {
                panel::show(&handle);
            }
            tauri::async_runtime::spawn(engine::start_session(handle.clone()));
            tauri::async_runtime::spawn(engine::load_environment(handle.clone()));
            #[cfg(target_os = "macos")]
            tauri::async_runtime::spawn(clipboard::watch(handle.clone()));
            #[cfg(target_os = "macos")]
            tauri::async_runtime::spawn(status::publish(handle.clone()));
            tauri::async_runtime::spawn(watch::watch(handle));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Valet failed to start");
    app.run(|handle, event| {
        if let RunEvent::ExitRequested { api, code, .. } = event {
            // Closing the last window must not quit the launcher.
            if code.is_none() {
                api.prevent_exit();
            }
        } else if let RunEvent::Exit = event {
            engine::save_frecency(handle);
        }
    });
}
