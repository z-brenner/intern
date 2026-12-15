#![forbid(unsafe_code)]

use tauri::Manager;

pub mod commands;
pub mod input_folder;
pub mod intake;
pub mod microsoft_intake;
pub mod model;
pub mod onboarding;
pub mod secrets;
pub mod sharepoint_root_verifier;
pub mod sharepoint_setup;
pub mod startup;
pub mod tray;

/// Whether the app reads a party that stands at the head of page one only
/// as a letter's inside address or under a decision's title as the one the
/// document is to or about, not as its sender
/// ([`intern_engine::party_direction`]). The bench keeps it off unless
/// asked (`intern-bench run --party-direction`), so replays compare against
/// the reading without it.
const PARTY_DIRECTION_CHECKS: bool = true;

pub fn run() {
    // First, so that even a panic inside Tauri's own setup leaves a record.
    startup::install_panic_hook();
    // Before any document is read or a stored reading validated again, so
    // every reading in this process is made under the same rules.
    intern_engine::party_direction::set_enabled(PARTY_DIRECTION_CHECKS);
    let builder = tauri::Builder::default()
        // One Intern per machine, and registered first as the plugin
        // requires. Autostart at sign-in followed by a click on the shortcut
        // otherwise runs two local models, two intake watchers, and two trays
        // against one queue database.
        .plugin(tauri_plugin_single_instance::init(
            commands::second_instance_launched,
        ))
        .plugin(tauri_plugin_dialog::init())
        // Opens the published user guide and the two SharePoint support links
        // (the provisioned site and the OneDrive download page) in the system
        // browser. A webview <a target="_blank"> has nowhere to go inside
        // Tauri, and the scope in capabilities/default.json admits only those
        // addresses.
        .plugin(tauri_plugin_opener::init())
        // Autostart entries launch Intern with "--minimized" so a sign-in
        // launch can go straight to the tray (when background mode allows it)
        // instead of opening a window nobody asked for. macOS keeps the
        // default LaunchAgent mechanism; Linux gets an XDG autostart entry in
        // ~/.config/autostart.
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg("--minimized")
                .build(),
        );
    // Checking for an update is automatic (at launch and on a timer) as
    // well as user-initiated from Settings; installing one never is - the
    // frontend only ever calls the installer after its own click, and the
    // plugin refuses anything not signed with this build's key regardless
    // of which path found it. Microsoft upload verification and hosted
    // inference are separate opt-in network integrations; see their
    // explicit permissions/privacy notices.
    //
    // Signed updates are published for Windows alone. A Linux package is
    // updated by its package manager, so there the updater is not registered
    // and Intern never asks for the release manifest at all
    // (`commands::updates_supported` tells the window why).
    #[cfg(not(target_os = "linux"))]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        .setup(|app| {
            let data = app.path().app_local_data_dir().ok();
            if let Some(data) = &data {
                startup::set_log_directory(data);
            }
            let arguments = commands::process_arguments();
            // Decided before initialization, which can take seconds on this
            // thread (see `shows_window_before_initialize`), from the settings
            // as it will read them: a file that cannot be read is the
            // defaults, which show the window.
            let starts_hidden = data
                .as_deref()
                .is_some_and(|data| commands::launch_starts_hidden(data, &arguments));
            if startup::shows_window_before_initialize(starts_hidden) {
                tray::show_main_window(app.handle());
            }
            // Returning the error made Tauri panic with "Failed to setup app"
            // and the process vanish with nothing said anywhere. A failed start
            // is reported instead, and setup succeeds without AppState: the
            // invoke guard below answers every command, and the dialog exits.
            let state = match commands::AppState::initialize(app.handle()) {
                Ok(state) => state,
                Err(error) => {
                    startup::report_failure(app.handle(), &error.code, &error.message);
                    return Ok(());
                }
            };
            let settings = state.settings_snapshot();
            let data = state.data_dir().to_path_buf();
            app.manage(state);
            app.manage(onboarding::OnboardingStore::new(
                data.join("ui-state.json"),
                sharepoint_setup::PACKAGED_DEPLOYMENT,
            ));
            tray::sync_tray(app.handle(), settings.run_in_background);
            // An update's installer starts Intern again with the arguments
            // the old process had. Documents among them were added when they
            // were sent; adding them again would file whatever is at those
            // paths now, without anyone asking.
            let relaunched = commands::is_update_relaunch(&data, &arguments, commands::unix_now());
            let documents = !relaunched && commands::launch_names_documents(&arguments);
            let shows_window = startup::shows_window_after_setup(startup::Startup::Ready {
                starts_hidden,
                documents,
            });
            app.resources_table()
                .add(ShutdownGuard(app.handle().clone()));
            // "Send to > Intern" with Intern not yet running starts it with the
            // documents as arguments.
            if documents {
                commands::queue_launch_documents(
                    app.handle(),
                    arguments,
                    std::env::current_dir().unwrap_or_default(),
                );
            }
            if shows_window {
                tray::show_main_window(app.handle());
            }
            Ok(())
        })
        // Close-to-tray. When background mode is on the close request is
        // prevented and the window merely hidden - no teardown of any kind
        // begins, so the deliberate close-time exit behavior for the normal
        // case is left completely alone: when background mode is off (or the
        // settings cannot be read) nothing here touches the event and the
        // window closes exactly as it always has.
        //
        // There is no AppState after a failed start, and then the close is
        // the ordinary one: hiding a window whose app cannot run would strand
        // it.
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && window.label() == "main"
                && window
                    .try_state::<commands::AppState>()
                    .is_some_and(|state| state.hide_window_on_close())
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(refused_without_app_state(tauri::generate_handler![
            onboarding::onboarding_status,
            onboarding::onboarding_complete,
            sharepoint_setup::onboarding_sharepoint_status,
            sharepoint_setup::onboarding_start_sharepoint_sync,
            sharepoint_setup::onboarding_activate,
            microsoft_intake::microsoft_intake_status,
            microsoft_intake::microsoft_sign_in_start,
            microsoft_intake::microsoft_sign_in_poll,
            microsoft_intake::microsoft_disconnect,
            microsoft_intake::microsoft_bind_intake,
            microsoft_intake::microsoft_open_sign_in,
            commands::queue_list,
            commands::input_copy,
            commands::intake_queue_existing,
            commands::queue_take_launch_report,
            commands::update_relaunch_expected,
            commands::updates_supported,
            commands::queue_pause,
            commands::queue_resume,
            commands::queue_cancel,
            commands::queue_retry,
            commands::queue_reanalyze,
            commands::queue_remove,
            commands::proposal_approve,
            commands::proposal_keep_original,
            commands::operation_undo,
            commands::document_open,
            commands::document_reveal,
            commands::viewer::document_file,
            commands::viewer::document_text,
            commands::settings_get,
            commands::settings_save,
            commands::setup_get,
            commands::setup_start,
            commands::setup_cancel,
            commands::setup_choose_existing,
            commands::history_clear,
            commands::history_list,
            commands::history_count,
            commands::history_export,
            commands::queue_discard_waiting,
            commands::queue_clear,
            commands::intake_status,
            commands::intake_scan_now,
            commands::folder_classify,
            commands::cloud_roots,
            commands::intake_folder_documents,
            commands::filed_folder_create,
            commands::inbox_folder_create,
            commands::onedrive_open,
            commands::descriptions_status,
            commands::descriptions_backfill,
            commands::house_rules_list,
            commands::house_rule_forget,
            commands::house_rule_use,
            commands::house_rule_check,
        ]))
        .build(tauri::generate_context!())
        .expect("error while running Intern")
        // Every ordinary way out of the app arrives here, and the pipeline is
        // still whole at this point, so llama-server and the parser worker are
        // stopped deliberately rather than left to the kernel. The job object
        // in intern-engine remains the backstop for the exits that never reach
        // this callback: a panic, a crash, and the updater's installer.
        .run(|app, event| {
            if matches!(
                event,
                tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
            ) {
                commands::shutdown_runtime(app);
            }
        });
}

/// Every command of Intern's own needs the state a failed start never
/// managed - some through `State`, which would refuse with Tauri's own
/// wording, and some by looking it up, which panics. After a failed start
/// they are all answered APP_NOT_READY instead, while the dialog saying why
/// is on screen. Plugin commands (the dialog, the updater) are not routed
/// through here and keep working.
fn refused_without_app_state<R: tauri::Runtime>(
    commands: impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static,
) -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
    move |invoke| {
        if invoke
            .message
            .webview_ref()
            .try_state::<commands::AppState>()
            .is_none()
        {
            invoke.resolver.reject(commands::app_not_ready());
            return true;
        }
        commands(invoke)
    }
}

/// Parked in the app's resource table for the sake of its `Drop`.
///
/// The updater's install step is the one exit nothing else here sees: it runs
/// the plugin's before-exit hook, hands the installer to the shell, and leaves
/// through `std::process::exit`. That hook is Tauri's `cleanup_before_exit`,
/// which clears this table - so dropping from it is the notice we get, and it
/// arrives while there is still time to release the binaries NSIS must
/// replace.
struct ShutdownGuard(tauri::AppHandle);

impl tauri::Resource for ShutdownGuard {}

impl Drop for ShutdownGuard {
    fn drop(&mut self) {
        commands::shutdown_runtime(&self.0);
    }
}
