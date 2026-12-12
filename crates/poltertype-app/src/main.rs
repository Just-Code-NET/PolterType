//! poltertype application entry point: wires the tray, global
//! keyboard listener, layout switcher and `SwitcherEngine` together,
//! registers the two built-in hotkeys, and spawns the focus-driven
//! wordlist-profile watcher.
//!
//! The Settings GUI is a separate process (`poltertype --settings`).
//! See `docs/ARCHITECTURE.md`.

// A tray-only app must not own a console: without this Windows links
// the binary as a CUI image and allocates a conhost the moment it is
// started by anything that is not already a console — which is every
// way a user launches it.
//
// Unconditional rather than `not(debug_assertions)`, so the shape we
// test is the shape we ship: the subsystem also decides whether a
// spawned plug-in inherits our console. Diagnostics do not depend on
// it — `init_tracing` writes to a file, and a GUI image still inherits
// standard handles. Ignored on every other platform.
#![windows_subsystem = "windows"]
#![forbid(unsafe_code)]

mod icon_render;
mod settings_ui;

mod bridges;
mod cli;
mod consts;
mod detectors;
mod enums;
mod hotkeys;
mod language_offer;
mod logging;
mod noop_emitter;
mod pack_fetch;
mod plugins;
mod settings_proc;
mod suggest_popup;
mod switcher_retry;
mod tray;
mod types;
mod updater;
mod user_dirs;

use crate::bridges::*;

use crate::cli::print_help;
use crate::consts::*;
use crate::detectors::*;
use crate::enums::*;
use crate::hotkeys::*;
use crate::logging::init_tracing;
use crate::noop_emitter::noop_emitter;
use crate::settings_proc::*;
use crate::suggest_popup::*;
use crate::switcher_retry::switcher_with_retry;
use crate::tray::*;
use crate::types::*;
use crate::updater::*;
use crate::user_dirs::*;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use parking_lot::RwLock;

use anyhow::{Context, Result};
use crossbeam_channel::{bounded, unbounded};
use global_hotkey::GlobalHotKeyManager;
use poltertype_core::audio::AudioPlayer;
use poltertype_core::engine::{
    DictionaryAddOrigin, EngineCommand, EngineDeps, SwitcherEngine, SwitcherEvent,
};
use poltertype_core::layouts::LayoutDb;
use poltertype_core::settings::{SettingsStore, TrayIconStyle};
use poltertype_detect::Detector;
use poltertype_input::{
    KeyEvent, ReplaySpeed, create_emitter, create_focus_tracker, create_key_gate, create_listener,
};
use poltertype_popup::{PopupModel, PopupUiEvent, create_popup};
use poltertype_tray::Tray;
use poltertype_types::LayoutId;
use tao::event::Event;
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tracing::{error, info, warn};
use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};

fn main() -> Result<()> {
    // Before `init_tracing` / single-instance on purpose: the settings
    // UI is a child process that would hit the lock and steal the
    // tray's log rotation, and `--help` / `--version` must stay cheap.
    let mut args = std::env::args().skip(1);
    if let Some(arg) = args.next() {
        match arg.as_str() {
            "--settings" | "-s" | "settings" => return settings_ui::run(false),
            // The tray uses this when the keyboard hooks failed to
            // start, so the user lands on the one screen that helps.
            "--setup" => return settings_ui::run(true),
            "--about" => return settings_ui::run_on(settings_ui::Pane::About),
            "--languages" => return settings_ui::run_on(settings_ui::Pane::Languages),
            "--plugins" => {
                return settings_ui::run_on(settings_ui::Pane::Plugins);
            }
            "--plugin-strings" => {
                let Some(id) = args.next() else {
                    eprintln!("poltertype: --plugin-strings needs a plug-in id");
                    return Err(anyhow::anyhow!("missing plug-in id"));
                };
                return cli::print_plugin_strings(&id);
            }
            "--install-plugin" => {
                let Some(dir) = args.next() else {
                    eprintln!("poltertype: --install-plugin needs the plug-in's directory");
                    return Err(anyhow::anyhow!("missing plug-in directory"));
                };
                return cli::install_plugin(&dir);
            }
            "--remove-plugin" => {
                let Some(id) = args.next() else {
                    eprintln!("poltertype: --remove-plugin needs a plug-in id");
                    return Err(anyhow::anyhow!("missing plug-in id"));
                };
                return cli::remove_plugin(&id);
            }
            "--version" | "-V" => {
                println!("{APP_NAME} {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            other => {
                eprintln!("poltertype: unknown argument `{other}`");
                print_help();
                return Err(anyhow::anyhow!("unknown CLI argument"));
            }
        }
    }

    let _log_guard = init_tracing();
    info!(version = env!("CARGO_PKG_VERSION"), "{APP_NAME} starting");

    // `single-instance` means something different by "id" on each OS —
    // on macOS a file path it flocks, which is why this is not just
    // `APP_ID`. See `poltertype_shell::instance_lock_id`.
    let config_dir = poltertype_core::settings::SettingsStore::project_dirs()
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|_| std::env::temp_dir());
    let Some(_instance) = poltertype_shell::acquire_instance_lock(APP_ID, &config_dir)
        .context("create single-instance lock")?
    else {
        warn!(
            "another instance is already running, exiting — if no PolterType window or tray \
             icon exists, look for a leftover PolterType or plug-in process"
        );
        return Ok(());
    };

    // ─── Settings ──────────────────────────────────────────────────
    let settings = match SettingsStore::load_or_default() {
        Ok(s) => Arc::new(s),
        Err(e) => {
            error!(?e, "could not load settings; aborting startup");
            return Err(anyhow::anyhow!(e));
        }
    };
    info!(path = ?settings.path(), "settings loaded");

    // Runs on every startup, so a config edited by hand takes effect too.
    poltertype_autostart::sync(
        settings.snapshot().general.autostart,
        poltertype_autostart::App {
            id: APP_ID,
            name: APP_NAME,
            icon: poltertype_shell::DESKTOP_ID,
        },
    );

    // A menu entry and an icon, written only where nothing has installed
    // them already: without them a Wayland session has no icon for our
    // windows to wear at all.
    poltertype_shell::install_desktop_entry();

    // ─── Layout switcher (built first so we can query active OS
    //                     layouts before loading the DB) ────────────
    // A missing backend is an alert, not an exit. Corrections cannot
    // switch anything without one, but the tray, the Setup pane that
    // explains why, and every other path stay reachable — and a session
    // that simply had not finished coming up no longer costs the user
    // their autostart.
    let mut switcher_alert: Option<String> = None;
    let layout_switcher: Arc<dyn poltertype_layout::LayoutSwitcher> = match switcher_with_retry() {
        Ok(s) => {
            info!(backend = s.backend_name(), "layout switcher ready");
            Arc::from(s)
        }
        Err(e) => {
            error!(?e, "no layout switcher backend; layout switching is off");
            switcher_alert = Some(e.to_string());
            Arc::new(poltertype_layout::UnavailableSwitcher)
        }
    };

    // ─── Layouts ───────────────────────────────────────────────────
    // Data files are resolved at runtime — see `docs/DATA_LAYOUT.md`.
    // Only the layouts the OS reports as enabled are loaded: saves the
    // FST RAM and stops the detector picking an unreachable layout.
    let data_dir = poltertype_core::resolve_data_dir().context("resolve data directory")?;
    info!(?data_dir, "data directory resolved");

    // Before the tray menu is built, and before any plug-in is asked
    // for anything: the menu's words come from this catalog, and a
    // plug-in is handed this locale when it is spawned. A language
    // picked later arrives as `SettingsChanged`.
    poltertype_core::i18n::init(
        &data_dir,
        Some(&settings.snapshot().general.ui_language),
        &poltertype_core::plugins::catalog_sources(&data_dir),
    );

    let active_os_layouts = match layout_switcher.list_active() {
        Ok(list) => {
            info!(active = ?list, count = list.len(), "OS active layouts");
            Some(list)
        }
        Err(e) => {
            // Fail-open: load every bundled layout. The detector and
            // the `apply_correction` pre-flight still guard the target.
            warn!(
                ?e,
                "could not query active OS layouts; loading every bundled layout"
            );
            None
        }
    };

    // `list_active` names languages, but a language is not a keyboard —
    // Bulgarian alone has three under `bg-BG` and a bundled mapping can
    // describe only one. A backend that cannot answer returns nothing
    // and the bundled tables stand.
    let os_keymaps = match layout_switcher.describe_keymaps() {
        Ok(maps) => {
            info!(
                count = maps.len(),
                described = ?maps.iter().map(|m| (&m.id, &m.variant)).collect::<Vec<_>>(),
                "OS keyboard descriptions"
            );
            maps
        }
        Err(e) => {
            warn!(
                ?e,
                "could not describe OS keyboards; using bundled mappings as-is"
            );
            Vec::new()
        }
    };

    let pack_roots = poltertype_core::languages::pack_roots(&data_dir);
    let user_wordlist_dir = poltertype_core::layouts::user_wordlist_dir();
    let user_layout_dir = poltertype_core::layouts::user_layout_dir();
    let layouts = Arc::new(
        LayoutDb::load(poltertype_core::layouts::LoadOptions {
            data_dir: Some(&data_dir),
            active_filter: active_os_layouts.as_deref(),
            user_layout_dir: user_layout_dir.as_deref(),
            user_wordlist_dir: user_wordlist_dir.as_deref(),
            os_keymaps: Some(&os_keymaps),
            pack_roots: &pack_roots,
        })
        .context("load layout DB")?,
    );
    info!(
        loaded = layouts.len(),
        ids = ?layouts.ids().collect::<Vec<_>>(),
        wordlist_overlay = ?user_wordlist_dir,
        layout_overlay = ?user_layout_dir,
        "layout DB ready"
    );
    let key_emitter = match create_emitter(ReplaySpeed::from_config(
        &settings.snapshot().engine.replay_speed,
    )) {
        Ok(e) => {
            info!(backend = e.backend_name(), "key emitter ready");
            Arc::from(e)
        }
        Err(e) => {
            warn!(?e, "no key emitter backend; corrections will be no-op");
            Arc::from(noop_emitter()) as Arc<dyn poltertype_input::KeyEmitter>
        }
    };
    // Created before the listener because on Linux/evdev the two share
    // the thread that owns the devices. Whether it can do anything is
    // decided once the listener starts — see `KeyGate::available`.
    let key_gate = create_key_gate(settings.snapshot().engine.hold_keys);

    let audio = Arc::new(AudioPlayer::new());
    audio.refresh_from(&settings);

    // The caret is only ever wanted for the suggestion tooltip, and on
    // Linux asking for it joins the accessibility bus — which is not a
    // private act: it flips a session-wide flag that Qt applications
    // read as "a screen reader is running" (issue #66). So the two
    // settings that could want it are consulted first.
    let focus_tracker = {
        let s = settings.snapshot();
        create_focus_tracker(s.suggestions.enabled && s.suggestions.caret_anchor)
    };
    info!(
        backend = focus_tracker.backend_name(),
        "focus tracker ready"
    );

    // Dictionary first (highest signal, and it tie-breaks tokens that
    // look plausible either way), word-plausibility as the fallback.
    // The engine stops at the first non-NoOpinion verdict.
    let dictionary = build_dictionary_detector(&layouts);
    // Shares the inner `Arc<RwLock>` with the detector inside the engine,
    // so "Reload Settings" and the profile watcher can swap dictionaries
    // without a restart. The suggester takes another clone of the same
    // handle, so a swap reaches suggestions too.
    let dict_reload_handle = dictionary.handle();
    let suggester = build_suggester(&layouts, dictionary.handle());
    let mut detectors: Vec<Box<dyn Detector>> = vec![
        Box::new(dictionary),
        Box::new(build_plausibility_detector(&layouts)),
    ];
    // Appended, never substituted: an AI plug-in only adds a voice. The
    // gates it has to pass are in `detectors::build_ai_detectors`.
    detectors.extend(build_ai_detectors(&settings.snapshot().ai));

    // ── Wordlist profile cache + focus watcher ───────────────────────
    //
    // One dictionary set per configured profile, built up front: the
    // FSTs are already Arc-shared, so this only rebuilds the user
    // overlays. Shared so the settings close-handler can rebuild it from
    // disk; without that, per-profile edits would need a tray restart.
    let profile_dict_cache: ProfileDictCache = Arc::new(RwLock::new(build_full_profile_cache(
        &layouts,
        &data_dir,
        &settings.snapshot().wordlists,
        user_wordlist_dir.as_deref(),
    )));
    info!(
        profiles = profile_dict_cache.read().len(),
        "wordlist profile cache built (including global baseline)"
    );

    // Set by the close-handler after a rebuild so the watcher re-applies
    // on its next tick even though the resolved profile did not change.
    // Otherwise editing words while focused on a profiled app has no
    // effect until the user alt-tabs away and back.
    let profile_force_reapply: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));

    // ─── Engine ────────────────────────────────────────────────────
    let (key_tx, key_rx) = bounded::<KeyEvent>(1024);
    let (engine_event_tx, engine_event_rx) = unbounded::<SwitcherEvent>();
    let (engine_cmd_tx, engine_cmd_rx) = unbounded::<EngineCommand>();

    // Cloned before the engine takes it: the layout poller publishes
    // LayoutChanged through the same channel.
    let engine_event_tx_for_poller = engine_event_tx.clone();

    // Opened once, and only where the feature is actually wanted: the
    // probe is a real connection, and on Wayland holding one means
    // holding a socket. `Err` is the ordinary answer on GNOME and
    // Cinnamon's Wayland sessions, which offer no way to read the
    // clipboard without taking focus — so it is logged as a fact about
    // the session, not as a failure.
    let clipboard: Option<Arc<dyn poltertype_input::Clipboard>> =
        if settings.snapshot().selection.enabled {
            match poltertype_input::selection_support().and_then(|()| poltertype_input::clipboard())
            {
                Ok(cb) => {
                    info!("selection conversion: clipboard available");
                    Some(Arc::from(cb))
                }
                Err(gap) => {
                    warn!(%gap, "selection conversion is on but unavailable here");
                    None
                }
            }
        } else {
            None
        };

    let engine = SwitcherEngine::new(EngineDeps {
        settings: Arc::clone(&settings),
        layouts: Arc::clone(&layouts),
        detectors,
        layout_switcher: Arc::clone(&layout_switcher),
        key_emitter: Arc::clone(&key_emitter),
        clipboard,
        key_gate: key_gate.clone(),
        focus_tracker: Arc::clone(&focus_tracker),
        audio: Arc::clone(&audio),
        out_tx: engine_event_tx,
        suggester: Some(suggester),
    });
    std::thread::Builder::new()
        .name("poltertype-engine".into())
        .spawn(move || engine.run(key_rx, engine_cmd_rx))
        .context("spawn engine thread")?;

    // ─── Input listener ────────────────────────────────────────────
    // A failure here turns off the app's whole reason to exist, so the
    // error text is kept and surfaced as an onboarding alert.
    let mut input_alert: Option<String> = None;
    let mut input_listener = match create_listener(&key_gate) {
        Ok(l) => Some(l),
        Err(e) => {
            warn!(
                ?e,
                "no input listener backend; engine will receive no events"
            );
            input_alert = Some(e.to_string());
            None
        }
    };
    if let Some(listener) = input_listener.as_mut() {
        match listener.start(key_tx) {
            Ok(()) => info!(
                backend = listener.backend_name(),
                holds_keys = key_gate.available(),
                "input listener started"
            ),
            Err(e) => {
                warn!(?e, "input listener failed to start");
                input_alert = Some(e.to_string());
            }
        }
    }

    // Listening works while posting does not: macOS with Input
    // Monitoring granted and Accessibility not. Nothing downstream fails
    // in that state — layouts still switch — so it is named here or
    // nowhere (issue #76).
    let setup_alert = if input_alert.is_some() {
        Some(InputAlert::NoHooks)
    } else if poltertype_input::setup::corrections_blocked() {
        warn!("corrections cannot be typed back: the Accessibility permission is missing");
        Some(InputAlert::NoCorrections)
    } else {
        None
    };

    // On Wayland/evdev the OS-level `global-hotkey` grab never sees
    // native input, but the evdev listener observes every key — so the
    // chords are detected off that stream instead. Never both paths for
    // one backend, so no double-fire.
    let use_keystream_hotkeys = input_listener
        .as_ref()
        .is_some_and(|l| l.backend_name() == "linux-wayland-evdev");

    // Arm the key-stream chords *before* the event loop, not after it
    // with the rest. Building the loop initialises GTK, and on a
    // session with no tray host that blocked for **25 seconds** —
    // measured on sway, 2026-08-27, where corrections were already
    // landing while the hotkeys were not yet armed. Half a minute of a
    // hotkey doing nothing is indistinguishable from a hotkey that
    // does not work. Only this path can be armed here: an OS-level
    // grab needs the manager, which needs the loop.
    //
    // Built from the live backends rather than probed: the tray knows
    // exactly what it started. The Settings window has neither backend
    // and probes instead — both then run the same resolver, which is
    // the only thing keeping the two from disagreeing (issue #31).
    let hk_env = poltertype_input::HotkeyEnvironment {
        observed_not_consumed: use_keystream_hotkeys,
        system_owns_ctrl_shift_space: layout_switcher.backend_name() == "macos-tis",
    };
    if use_keystream_hotkeys {
        let cfg = settings.snapshot().hotkeys;
        apply_hotkeys(
            &cfg.pause_toggle,
            &cfg.manual_switch_last,
            hk_env,
            true,
            None,
            &engine_cmd_tx,
            None,
        );
    }

    // ─── Tao event loop + tray + global hotkeys ────────────────────
    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    // Tray-only app: on macOS `LSUIElement` alone does not keep us out
    // of the Dock, because tao applies its own activation policy over
    // it. Must happen before `run`.
    poltertype_shell::keep_out_of_dock(&mut event_loop);

    let menu = Menu::new();
    // Every entry below is created wordless on purpose:
    // `tray::relabel_menu` writes them all once the menu is assembled,
    // and writes them again when the interface language changes, so the
    // words live in exactly one place.
    //
    // Only when something the app needs failed to come up.
    let item_setup =
        (setup_alert.is_some() || switcher_alert.is_some()).then(|| MenuItem::new("", true, None));
    if let Some(item) = item_setup.as_ref() {
        menu.append_items(&[item, &PredefinedMenuItem::separator()])
            .context("populate tray alert entry")?;
    }
    let item_settings_ui = MenuItem::new("", true, None);
    let item_settings_file = MenuItem::new("", true, None);
    let item_logs = MenuItem::new("", true, None);
    let item_wordlists = MenuItem::new("", true, None);
    let item_layouts = MenuItem::new("", true, None);
    let item_reload = MenuItem::new("", true, None);
    // Auto-switching may have been left off in a previous run.
    let start_paused = settings.snapshot().general.paused;
    let mut tray_style = TrayIconStyle::from_config(&settings.snapshot().general.tray_icon);
    if start_paused {
        // Said out loud: an app that does nothing because of a state it
        // remembered is the hardest kind to diagnose from a log.
        info!("auto-switch starts off — remembered from config.toml");
    }
    let item_pause = MenuItem::new(tray::pause_item_label(start_paused), true, None);

    // One dual-purpose entry — "Check for updates…" or "⟳ Restart to
    // update"; hidden entirely when `[updates].enabled` is off.
    let updates_enabled = settings.snapshot().updates.enabled;
    let mut update_pending = if updates_enabled {
        report_previous_install_failure();
        pending_for_this_build()
    } else {
        None
    };
    let item_update = updates_enabled.then(|| MenuItem::new("", true, None));

    let item_about = MenuItem::new("", true, None);
    let item_quit = MenuItem::new("", true, None);
    // Words a tooltip offered and lost, so the offer can be taken up
    // later (issue #38). Always here and always openable: an entry that
    // comes and goes is harder to find than one that says it is empty,
    // and a disabled one answers a click with nothing at all.
    let menu_deferred = Submenu::new("", true);
    menu.append_items(&[
        &item_settings_ui,
        &item_settings_file,
        &item_logs,
        &item_wordlists,
        &item_layouts,
        &item_reload,
        &PredefinedMenuItem::separator(),
        &item_pause,
        &menu_deferred,
        &PredefinedMenuItem::separator(),
    ])
    .context("populate tray menu")?;
    if let Some(item) = item_update.as_ref() {
        menu.append_items(&[item, &PredefinedMenuItem::separator()])
            .context("populate tray update entry")?;
    }
    menu.append_items(&[&item_about, &item_quit])
        .context("populate tray menu tail")?;

    // Every entry exists now, so one pass can write all of them — and
    // the same pass runs again on a language change.
    let tray_menu = TrayMenu {
        setup: item_setup.clone(),
        settings_ui: item_settings_ui.clone(),
        settings_file: item_settings_file.clone(),
        logs: item_logs.clone(),
        wordlists: item_wordlists.clone(),
        layouts: item_layouts.clone(),
        reload: item_reload.clone(),
        deferred: menu_deferred.clone(),
        update: item_update.clone(),
        about: item_about.clone(),
        quit: item_quit.clone(),
    };
    relabel_menu(&tray_menu, setup_alert, update_pending.as_ref());

    // Plug-ins last, so the app's own entries keep their position and
    // a plug-in can never push Quit off the bottom of the menu.
    let discovered = poltertype_core::plugins::extensions(&data_dir);
    let mut plugin_menu = plugins::PluginMenu::build(discovered, &menu)?;
    let mut supervisor = plugins::Supervisor::new();
    supervisor.start_all(plugin_menu.extensions());
    for ext in plugin_menu.extensions() {
        info!(
            id = %ext.id,
            version = %ext.version,
            development = ext.development,
            service = supervisor.is_running(&ext.id),
            "plug-in loaded"
        );
    }

    let setup_id = item_setup.as_ref().map(|i| i.id().clone());
    let update_id = item_update.as_ref().map(|i| i.id().clone());
    let settings_ui_id = item_settings_ui.id().clone();
    let settings_file_id = item_settings_file.id().clone();
    let logs_id = item_logs.id().clone();
    let wordlists_id = item_wordlists.id().clone();
    let layouts_id = item_layouts.id().clone();
    let reload_id = item_reload.id().clone();
    let pause_id = item_pause.id().clone();
    let about_id = item_about.id().clone();
    let quit_id = item_quit.id().clone();

    // Initial icon: query the OS for the current layout so we don't
    // flash a "??" before the first LayoutChanged event arrives.
    let initial_layout: Option<LayoutId> = layout_switcher.current().ok();
    // Sampled once: the probe shells out, and the icon is rebuilt on
    // every layout change. A desktop whose theme flips mid-session gets
    // the right letters at the next restart — and the halo in the
    // meantime.
    let polarity = icon_render::PanelPolarity::from_prefers_dark(
        crate::settings_ui::system_theme::system_prefers_dark(),
    );
    let initial_icon = match initial_layout.as_ref() {
        Some(l) => icon_render::for_layout(l, start_paused, false, tray_style, polarity)?,
        None => icon_render::unknown(false)?,
    };

    // Ask before building, not after: on Linux the tray library is
    // `dlopen`ed, and its absence aborts the process from inside a
    // dependency with a message nobody can act on. See `poltertype-tray`.
    if let Some(reason) = poltertype_tray::unavailable_reason() {
        error!("{reason}");
        anyhow::bail!("system tray unavailable");
    }

    // Before the tray exists: the GTK backend greets its construction
    // with a deprecation warning meant for whoever links it, not for
    // the user reading the journal. See `poltertype-tray`.
    poltertype_tray::quiet_gtk_tray_logs();

    let (tip_name, tip_detail) = tooltip_for(initial_layout.as_ref(), start_paused, setup_alert, 0);
    let tray = Tray::new(Box::new(menu), initial_icon, &tip_name, &tip_detail)
        .context("build tray icon")?;
    apply_tray_visibility(&tray, tray_style);

    // Deliberately on the error path, not gated by
    // `show_notifications`: without hooks the app silently does nothing.
    if let Some(reason) = input_alert.as_deref() {
        spawn_error_notification(format!(
            "Keyboard hooks are unavailable — automatic layout switching is off.\n\
             {reason}\n\
             The tray menu's setup entry shows what is missing and how to fix it."
        ));
    } else if setup_alert == Some(InputAlert::NoCorrections) {
        spawn_error_notification(
            "PolterType can switch layouts but cannot correct words: the \
             Accessibility permission is missing.\n\
             Grant it in System Settings → Privacy & Security → Accessibility, \
             then restart PolterType."
                .to_owned(),
        );
    }

    // `MenuItem` is internally Arc-shared, so this clone is a refcount.
    let item_pause_for_loop = item_pause.clone();

    // Only on the path that uses it. On the Wayland/evdev backend the
    // chords are read off the key stream and nothing is ever registered
    // here — but creating the manager still starts `global-hotkey`'s
    // X11 thread, which segfaults on a session with no display. That is
    // how a Wayland-only machine used to die at "entering event loop".
    let hotkey_manager = if use_keystream_hotkeys {
        None
    } else if poltertype_input::wait_for_hotkey_backend(SWITCHER_PROBE_WINDOW) {
        Some(GlobalHotKeyManager::new().context("create global-hotkey manager")?)
    } else {
        // Same window as the layout backend, same reasoning: being
        // early is not the same as being unsupported. Past it, the app
        // is worth more without its chords than not at all.
        warn!(
            "no X display after {}s; starting without OS-level hotkeys",
            SWITCHER_PROBE_WINDOW.as_secs()
        );
        None
    };
    let hk_cfg = settings.snapshot().hotkeys;
    let mut active_hotkeys = apply_hotkeys(
        &hk_cfg.pause_toggle,
        &hk_cfg.manual_switch_last,
        hk_env,
        use_keystream_hotkeys,
        hotkey_manager.as_ref(),
        &engine_cmd_tx,
        None,
    );

    // Smart commands are text triggers consulted on every word
    // boundary, never global hotkeys — see `poltertype_core::commands`.

    spawn_event_bridges(event_loop.create_proxy(), engine_event_rx.clone())?;

    // Suggestion tooltip. The backend spawns its own thread (or is a
    // noop on platforms without an overlay path); clicks and timeouts
    // come back through the popup bridge as `UserEvent::Popup`.
    let (popup_event_tx, popup_event_rx) = unbounded::<PopupUiEvent>();
    let popup = create_popup(popup_event_tx);
    spawn_popup_bridge(event_loop.create_proxy(), popup_event_rx)?;
    let focus_for_popup = Arc::clone(&focus_tracker);
    // The model on screen, kept so the keyboard highlight can re-show
    // it with a row selected.
    let mut shown_popup: Option<PopupModel> = None;

    // The worker owns every network call this app makes; the event loop
    // only sees results. `check_now_tx` cuts its sleep short, bounded at
    // 1 because a double click wants one check, not a queue.
    let (check_now_tx, check_now_rx) = bounded::<()>(1);
    if updates_enabled {
        spawn_update_worker(
            event_loop.create_proxy(),
            Arc::clone(&settings),
            check_now_rx,
        )?;
    } else {
        info!("automatic updates are disabled in config.toml; no update checks will be made");
    }

    spawn_layout_poller(Arc::clone(&layout_switcher), engine_event_tx_for_poller)?;
    spawn_config_watcher(
        event_loop.create_proxy(),
        Arc::clone(&settings),
        engine_cmd_tx.clone(),
    )?;

    // Only English ships in the installer: fetch what the OS keyboards
    // lack. An unknown OS list means no keyboards, never "all of them".
    let ignored = settings.snapshot().languages.ignored;
    let keyboards: Vec<LayoutId> = active_os_layouts
        .iter()
        .flatten()
        .filter(|id| !ignored.contains(id))
        .cloned()
        .collect();
    pack_fetch::start(
        keyboards,
        data_dir.clone(),
        settings.snapshot().updates.enabled,
        event_loop.create_proxy(),
    )?;

    if !profile_dict_cache.read().is_empty() {
        spawn_profile_watcher(
            Arc::clone(&focus_tracker),
            Arc::clone(&settings),
            Arc::clone(&profile_dict_cache),
            Arc::clone(&profile_force_reapply),
            dict_reload_handle.handle(),
        )?;
    }

    let settings_path: PathBuf = settings.path().to_owned();
    let log_dir: Option<PathBuf> = SettingsStore::log_dir().ok();
    let cmd_tx_for_loop = engine_cmd_tx.clone();
    let settings_for_loop = Arc::clone(&settings);
    let emitter_for_loop = Arc::clone(&key_emitter);

    // Handed to every settings-UI spawn: the close handler runs on a
    // thread of its own, and the hotkey grabs it needs re-applied live
    // in the event loop.
    let settings_proxy = event_loop.create_proxy();

    let mut tray_state = TrayState {
        layout: initial_layout,
        paused: start_paused,
        input_alert: setup_alert,
        attention: 0,
        style: tray_style,
        polarity,
    };
    let mut deferred = DeferredWords::new();
    // The rows currently in the submenu, so a click can be turned back
    // into the word it stands for. Rebuilt whenever the list changes.
    let mut deferred_rows: Vec<(tray_icon::menu::MenuId, LayoutId, String)> = Vec::new();
    // Once before anything is missed, so the submenu says so instead of
    // opening on nothing.
    rebuild_deferred_menu(&menu_deferred, &deferred, &mut deferred_rows, &layouts);

    // Opened rather than only offered: the user is already typing and
    // watching words stay wrong, and the menu entry is easy to miss.
    if setup_alert == Some(InputAlert::NoCorrections) {
        spawn_setup_ui(SettingsCloseDeps {
            settings: Arc::clone(&settings),
            layouts: Arc::clone(&layouts),
            data_dir: data_dir.clone(),
            user_wordlist_dir: user_wordlist_dir.clone(),
            dict_reload_handle: dict_reload_handle.handle(),
            profile_dict_cache: Arc::clone(&profile_dict_cache),
            profile_force_reapply: Arc::clone(&profile_force_reapply),
            reload_tx: cmd_tx_for_loop.clone(),
            proxy: settings_proxy.clone(),
        });
    }

    info!("entering event loop");
    // A slow heartbeat, so a mode changed from the command line — or an
    // authority that expired on its own — reaches the menu without a
    // click. A thread rather than `ControlFlow::WaitUntil`: the GTK
    // backend never delivers the timed wake-up, and the timer version
    // silently never fired.
    //
    // Armed only when there is a plug-in to watch. A service counts even
    // if it reports no state: this is also the only thing that notices
    // one dying.
    if plugin_menu.reports_state() || supervisor.has_services() {
        let proxy = event_loop.create_proxy();
        std::thread::Builder::new()
            .name("plugin-state".into())
            .spawn(move || {
                while proxy.send_event(UserEvent::PluginState).is_ok() {
                    std::thread::sleep(PLUGIN_STATE_INTERVAL);
                }
            })
            .context("cannot start the plug-in state heartbeat")?;
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::PacksUnavailable(stems)) => {
                // Once per dictionary, and not over the Setup window,
                // which is what the user needs first.
                let offered = settings_for_loop.snapshot().languages.offered;
                let fresh: Vec<String> = stems
                    .into_iter()
                    .filter(|stem| !offered.contains(stem))
                    .collect();
                if !fresh.is_empty() && setup_alert != Some(InputAlert::NoCorrections) {
                    info!(?fresh, "asking about dictionaries that were not fetched");
                    spawn_languages_ui(SettingsCloseDeps {
                        settings: Arc::clone(&settings_for_loop),
                        layouts: Arc::clone(&layouts),
                        data_dir: data_dir.clone(),
                        user_wordlist_dir: user_wordlist_dir.clone(),
                        dict_reload_handle: dict_reload_handle.handle(),
                        profile_dict_cache: Arc::clone(&profile_dict_cache),
                        profile_force_reapply: Arc::clone(&profile_force_reapply),
                        reload_tx: cmd_tx_for_loop.clone(),
                        proxy: settings_proxy.clone(),
                    });
                    if let Err(e) = settings_for_loop.update(|s| s.languages.offered.extend(fresh))
                    {
                        warn!(?e, "could not record the dictionary offer");
                    }
                }
            }
            Event::UserEvent(UserEvent::PacksChanged) => {
                // Dictionaries came or went while we run: rebuild the
                // set the engine reads, no restart.
                let loaded = reload_user_dictionaries(&dict_reload_handle, &layouts, &data_dir);
                info!(
                    dicts = loaded,
                    "language packs changed; dictionaries reloaded"
                );
            }
            Event::UserEvent(UserEvent::SettingsChanged) => {
                // The interface language, which the menu cannot re-read
                // on its own: these words were written when it was
                // built, and this is the only process that outlives the
                // window they were changed in.
                let language = settings_for_loop.snapshot().general.ui_language;
                let catalogs = poltertype_core::plugins::catalog_sources(&data_dir);
                if poltertype_core::i18n::reload(&data_dir, Some(&language), &catalogs) {
                    relabel_menu(&tray_menu, setup_alert, update_pending.as_ref());
                    // Rebuilt rather than relabelled: an empty list is a
                    // translated row of its own.
                    rebuild_deferred_menu(&menu_deferred, &deferred, &mut deferred_rows, &layouts);
                    refresh_tray(&tray, &item_pause, &tray_state);
                }
                // The tray icon's style, which nothing else re-reads:
                // the icon is redrawn from `TrayState`, and the state
                // is where the old style is still remembered.
                let style =
                    TrayIconStyle::from_config(&settings_for_loop.snapshot().general.tray_icon);
                if style != tray_style {
                    tray_style = style;
                    tray_state.style = style;
                    apply_tray_visibility(&tray, style);
                    refresh_tray(&tray, &item_pause, &tray_state);
                }
                // The replay pacing, which the emitter holds rather
                // than re-reads: built once at startup, so before this
                // a faster setting meant restarting the app (issue
                // #67). The engine's own share of the same setting is
                // read per correction and needs nothing here.
                emitter_for_loop.set_replay_speed(ReplaySpeed::from_config(
                    &settings_for_loop.snapshot().engine.replay_speed,
                ));
                // The chords, and only the chords: whoever sent this —
                // the window's close handler, or the config watcher —
                // re-read the file and refreshed the rest first.
                let cfg = settings_for_loop.snapshot().hotkeys;
                active_hotkeys = apply_hotkeys(
                    &cfg.pause_toggle,
                    &cfg.manual_switch_last,
                    hk_env,
                    use_keystream_hotkeys,
                    hotkey_manager.as_ref(),
                    &cmd_tx_for_loop,
                    Some(active_hotkeys),
                );
            }
            Event::UserEvent(UserEvent::PluginState) => {
                // Before the menu refresh, not after: a plug-in's state
                // command answers the same dead or alive, so the tray
                // would keep showing a mode nothing is enforcing.
                announce_departed(supervisor.reap());
                plugin_menu.refresh();
                sync_attention(&tray, &item_pause, &mut tray_state, &plugin_menu);
            }
            Event::UserEvent(UserEvent::Menu(id)) => {
                announce_departed(supervisor.reap());
                if let Some((layout, word)) = deferred_rows
                    .iter()
                    .find(|(rid, _, _)| *rid == id)
                    .map(|(_, l, w)| (l.clone(), w.clone()))
                {
                    // Same route as the tooltip's own row, so the two
                    // cannot drift apart: the engine owns no files.
                    match add_word_to_user_overlay(&layout, &word, &dict_reload_handle) {
                        Ok(()) => {
                            deferred.take(&layout, &word);
                            rebuild_deferred_menu(
                                &menu_deferred,
                                &deferred,
                                &mut deferred_rows,
                                &layouts,
                            );
                        }
                        Err(e) => warn!(?e, "could not add the deferred word"),
                    }
                } else if plugin_menu.handle(&id) {
                    // Belonged to a plug-in, which has re-read its state:
                    // the mark has to move with it, or clearing a queue
                    // looks like a click that did nothing for another
                    // fifteen seconds.
                    sync_attention(&tray, &item_pause, &mut tray_state, &plugin_menu);
                } else if id == quit_id {
                    info!("Quit clicked — shutting down");
                    if let Some(mut listener) = input_listener.take() {
                        listener.stop();
                    }
                    // Before anything on disk is replaced: a plug-in
                    // service still running through an update would be
                    // a process whose binary moved under it.
                    supervisor.stop_all();
                    settings_proc::kill_settings_ui();
                    // The one safe moment: the user is done typing, the
                    // hook is down, and nothing we replace is in use. No
                    // relaunch — they asked for the app to go away.
                    if let Some(pending) = update_pending.as_ref() {
                        apply_now(
                            pending,
                            false,
                            &settings.snapshot().updates.local_signing_identity,
                        );
                    }
                    *control_flow = ControlFlow::Exit;
                } else if Some(&id) == update_id.as_ref() {
                    match update_pending.as_ref() {
                        Some(pending) => {
                            info!(version = %pending.version, "Restart to update clicked");
                            // Hand off first and take the app down
                            // second: nothing is waiting for this
                            // process unless an installer really
                            // started, and quitting anyway is what
                            // turned a failed update into a machine
                            // with no PolterType running on it.
                            settings_proc::kill_settings_ui();
                            if apply_now(
                                pending,
                                true,
                                &settings.snapshot().updates.local_signing_identity,
                            ) {
                                if let Some(mut listener) = input_listener.take() {
                                    listener.stop();
                                }
                                // A plug-in service outliving the swap
                                // is a process whose binary moved under
                                // it — the same reason Quit stops them.
                                supervisor.stop_all();
                                *control_flow = ControlFlow::Exit;
                            } else {
                                // Re-read rather than assume: a
                                // discarded update is gone from disk,
                                // a failed hand-off is still staged,
                                // and the menu must say which.
                                update_pending = pending_for_this_build();
                                if let Some(item) = item_update.as_ref() {
                                    refresh_menu_item(item, update_pending.as_ref());
                                }
                            }
                        }
                        None => {
                            info!("manual update check");
                            let _ = check_now_tx.try_send(());
                        }
                    }
                } else if id == settings_ui_id {
                    spawn_settings_ui(SettingsCloseDeps {
                        settings: Arc::clone(&settings_for_loop),
                        layouts: Arc::clone(&layouts),
                        data_dir: data_dir.clone(),
                        user_wordlist_dir: user_wordlist_dir.clone(),
                        dict_reload_handle: dict_reload_handle.handle(),
                        profile_dict_cache: Arc::clone(&profile_dict_cache),
                        profile_force_reapply: Arc::clone(&profile_force_reapply),
                        reload_tx: cmd_tx_for_loop.clone(),
                        proxy: settings_proxy.clone(),
                    });
                } else if id == about_id {
                    spawn_about_ui(SettingsCloseDeps {
                        settings: Arc::clone(&settings_for_loop),
                        layouts: Arc::clone(&layouts),
                        data_dir: data_dir.clone(),
                        user_wordlist_dir: user_wordlist_dir.clone(),
                        dict_reload_handle: dict_reload_handle.handle(),
                        profile_dict_cache: Arc::clone(&profile_dict_cache),
                        profile_force_reapply: Arc::clone(&profile_force_reapply),
                        reload_tx: cmd_tx_for_loop.clone(),
                        proxy: settings_proxy.clone(),
                    });
                } else if id == settings_file_id {
                    open_path(&settings_path, "settings file");
                } else if id == logs_id {
                    if let Some(dir) = log_dir.as_ref() {
                        let _ = std::fs::create_dir_all(dir);
                        open_path(dir, "log directory");
                    } else {
                        warn!("log directory unknown");
                    }
                } else if id == wordlists_id {
                    match ensure_user_wordlist_dir() {
                        Ok(dir) => open_path(&dir, "user wordlists folder"),
                        Err(e) => warn!(?e, "could not prepare user wordlists folder"),
                    }
                } else if id == layouts_id {
                    // New layouts here are picked up only on app restart.
                    match ensure_user_layout_dir() {
                        Ok(dir) => open_path(&dir, "user layouts folder"),
                        Err(e) => warn!(?e, "could not prepare user layouts folder"),
                    }
                } else if id == reload_id {
                    // Also re-reads the user overlays, which is what
                    // lets added vocabulary apply without a restart.
                    let reloaded_dicts =
                        reload_user_dictionaries(&dict_reload_handle, &layouts, &data_dir);
                    match settings_for_loop.reload() {
                        Ok(changed) => {
                            info!(
                                config_changed = changed,
                                dicts_reloaded = reloaded_dicts,
                                "Reload Settings"
                            );
                            if changed {
                                let _ = cmd_tx_for_loop.send(EngineCommand::SettingsReloaded);
                                let cfg = settings_for_loop.snapshot().hotkeys;
                                active_hotkeys = apply_hotkeys(
                                    &cfg.pause_toggle,
                                    &cfg.manual_switch_last,
                                    hk_env,
                                    use_keystream_hotkeys,
                                    hotkey_manager.as_ref(),
                                    &cmd_tx_for_loop,
                                    Some(active_hotkeys),
                                );
                            }
                        }
                        Err(e) => warn!(?e, "could not reload config.toml"),
                    }
                } else if id == pause_id {
                    let _ = cmd_tx_for_loop.send(EngineCommand::TogglePause);
                } else if Some(&id) == setup_id.as_ref() {
                    // The Setup pane, not a browser tab: it says what is
                    // missing *on this machine* and re-checks after the
                    // user has fixed it.
                    spawn_setup_ui(SettingsCloseDeps {
                        settings: Arc::clone(&settings_for_loop),
                        layouts: Arc::clone(&layouts),
                        data_dir: data_dir.clone(),
                        user_wordlist_dir: user_wordlist_dir.clone(),
                        dict_reload_handle: dict_reload_handle.handle(),
                        profile_dict_cache: Arc::clone(&profile_dict_cache),
                        profile_force_reapply: Arc::clone(&profile_force_reapply),
                        reload_tx: cmd_tx_for_loop.clone(),
                        proxy: settings_proxy.clone(),
                    });
                }
            }
            Event::UserEvent(UserEvent::Hotkey(id)) => {
                if active_hotkeys.pause.owns_event(id) {
                    let _ = cmd_tx_for_loop.send(EngineCommand::TogglePause);
                } else if active_hotkeys.switch_last.owns_event(id) {
                    let _ = cmd_tx_for_loop.send(EngineCommand::SwitchLastForcefully);
                }
            }
            Event::UserEvent(UserEvent::Engine(ev)) => match ev {
                SwitcherEvent::SuggestionsReady {
                    generation,
                    original,
                    entries,
                    timeout,
                    accept_modifiers,
                    function_keys,
                    arrows,
                    enter_held,
                } => {
                    shown_popup = Some(show_suggestion_popup(
                        popup.as_ref(),
                        &focus_for_popup,
                        &settings_for_loop.snapshot().suggestions,
                        PopupOffer {
                            generation,
                            original,
                            entries,
                            timeout,
                            accept_modifiers,
                            function_keys,
                            arrows,
                            enter_held,
                        },
                    ));
                }
                SwitcherEvent::SuggestionHighlighted { generation, index } => {
                    if let Some(model) = shown_popup.as_mut().filter(|m| m.generation == generation)
                    {
                        model.selected = Some(index);
                        popup.show(model.clone());
                    }
                }
                SwitcherEvent::SuggestionsDismissed { .. } => {
                    shown_popup = None;
                    popup.hide();
                }
                SwitcherEvent::SuggestionApplied { .. } => {
                    // The engine already played the sound; the tooltip
                    // hid on click. Nothing tray-side to update, and
                    // the replacement text stays out of the logs.
                    info!("suggestion applied");
                }
                SwitcherEvent::AddToDictionary {
                    layout,
                    word,
                    origin,
                } => {
                    match add_word_to_user_overlay(&layout, &word, &dict_reload_handle) {
                        // Only the implicit route announces itself —
                        // see `spawn_dictionary_add_notification`.
                        Ok(()) => {
                            if origin == DictionaryAddOrigin::UndoneCorrection
                                && settings_for_loop.snapshot().general.show_notifications
                            {
                                spawn_dictionary_add_notification(&layouts, &layout, &word);
                            }
                        }
                        Err(e) => {
                            warn!(?e, "could not add the word to the user wordlist overlay");
                        }
                    }
                }
                SwitcherEvent::DictionaryOfferMissed { layout, word } => {
                    deferred.push(layout, word);
                    rebuild_deferred_menu(&menu_deferred, &deferred, &mut deferred_rows, &layouts);
                }
                other => handle_engine_event(
                    other,
                    &tray,
                    &item_pause_for_loop,
                    &mut tray_state,
                    &settings_for_loop,
                    &layouts,
                ),
            },
            Event::UserEvent(UserEvent::Popup(pe)) => match pe {
                PopupUiEvent::Accepted { generation, index } => {
                    let _ = cmd_tx_for_loop.send(EngineCommand::AcceptSuggestion {
                        generation,
                        index,
                        from_pointer: true,
                    });
                }
                PopupUiEvent::TimedOut { generation } => {
                    let _ = cmd_tx_for_loop.send(EngineCommand::DismissSuggestions { generation });
                }
            },
            Event::UserEvent(UserEvent::Update(outcome)) => {
                match outcome {
                    UpdateOutcome::Staged(pending) => {
                        // Once, on the transition — the worker stages a
                        // given version only once, so nobody is nagged.
                        let already_known = update_pending
                            .as_ref()
                            .is_some_and(|p| p.version == pending.version);
                        update_pending = Some(*pending);
                        if !already_known {
                            if let Some(p) = update_pending.as_ref() {
                                spawn_update_notification(&p.version);
                            }
                        }
                    }
                    UpdateOutcome::UpToDate | UpdateOutcome::Cleared => update_pending = None,
                    // Already logged by the worker. A failed check is not
                    // news, and it must not cost a user the button to
                    // install an update that is already staged.
                    UpdateOutcome::Failed => {}
                }
                if let Some(item) = item_update.as_ref() {
                    refresh_menu_item(item, update_pending.as_ref());
                }
            }
            _ => {}
        }
    });
}
