//! Horizon on Android (Starling): the cdylib's entry points.
//!
//! The crate root of horizon-android (crates/horizon-android/Cargo.toml). Android and the JVM look
//! these up by name in the library, so they live here, in the library that is linked last; each
//! one calls `horizon_client::android`, where the game's Android hooks and its start-up are.
#![cfg(target_os = "android")]

use winit::platform::android::activity::AndroidApp;

/// android-activity's entry point calls it on the game's thread.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    horizon_client::android::main(app, install_platform, start);
}

/// What the desktop's mod host installs before the engine starts (horizon-mod-host's `main_with`,
/// crates/horizon-mod-host/src/loading.rs), in its order: the engine's seal, the mods'
/// instrumentation, the engine platform socket (packages, registration data, parts, profiler) and
/// the render points. The phone starts the engine from here instead of through `main_with`, which
/// loads native libraries next to an executable the phone does not have; without these the game
/// stops at its first mod guard ("engine platform socket is not installed").
fn install_platform() -> Result<(), String> {
    horizon_engine_slots::install_seal(mod_points::__private::seal)
        .map_err(|error| format!("engine seal: {error}"))?;
    mod_platform::__private::initialize()
        .map_err(|error| format!("mod instrumentation is unavailable: {error}"))?;
    horizon_engine_slots::install_platform(horizon_engine_slots::Platform {
        install_packages: mod_platform::__private::install_packages,
        install_registration_data: mod_platform::__private::install_registration_data,
        install_parts: mod_platform::__private::install_parts,
        profiler_is_enabled: mod_platform::__private::profiler::is_enabled,
        profiler_start: mod_platform::__private::profiler::start,
        profiler_stop: mod_platform::__private::profiler::stop,
        profiler_summary: mod_platform::__private::profiler::summary,
        profiler_firefox_profile: mod_platform::__private::profiler::firefox_profile,
    })
    .map_err(|error| error.to_string())?;
    mod_render::render::install();
    Ok(())
}

/// Where the native mod libraries for this game build are, in the app's own storage
/// (`HORIZON_PRIVATE`): `native-mods.json`, each mod's library, and each mod's package in
/// `horizon-native-mods/<id>/`, as the desktop keeps them beside its fixed executable.
const NATIVE_LIBRARIES: &str = "native-libs";

/// The engine's start with the native mod libraries of [`NATIVE_LIBRARIES`], loaded as the
/// desktop's fixed executable loads the ones beside it (horizon-mod-host's `open`, then
/// `load_code`). A build of this library with native mods compiled in
/// (packaging/android/native_build.sh) has none in that folder.
fn start(startup: horizon_client::entry::Startup) {
    let (entries, slots, native) = native_libraries();
    horizon_client::entry::start(
        native,
        move |native, launch| horizon_mod_host::load_code(entries, &slots, native, launch),
        horizon_mod_host::code_runtime(),
        startup,
    );
}

/// The native mod libraries of [`NATIVE_LIBRARIES`], checked and opened, with their packages. Each
/// was built for this exact game build (its `horizon_native_build`). A folder that does not check
/// out is left out with a line in logcat, and the game starts without those mods.
fn native_libraries() -> (
    Vec<mod_platform::ModEntry>,
    Vec<horizon_mod_host::SlotListener>,
    horizon_mod_package::runtime::Runtime,
) {
    let Some(private) = std::env::var_os("HORIZON_PRIVATE") else {
        return Default::default();
    };
    let folder = std::path::PathBuf::from(private).join(NATIVE_LIBRARIES);
    if !folder.join("native-mods.json").is_file() {
        return Default::default();
    }
    let opened = match horizon_mod_host::open(&folder) {
        Ok(opened) => opened,
        Err(error) => {
            horizon_client::android::warn(&format!("native mods left out: {error}"));
            return Default::default();
        }
    };
    match horizon_mod_host::packages_beside(&folder, opened.built) {
        Ok(native) => {
            horizon_client::android::set_native_libs_opened(
                opened.built.iter().map(|built| built.id).collect(),
            );
            (opened.entries, opened.slots, native)
        }
        Err(error) => {
            // Their patch copies are installed already; none of their hooks will be called.
            horizon_client::android::warn(&format!("native mods left out: {error}"));
            Default::default()
        }
    }
}

/// `StarlingActivity.onStorage`, called on the UI thread before the game's thread starts.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_StarlingActivity_onStorage(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    folder: jni::objects::JString,
) {
    if folder.is_null() {
        return;
    }
    if let Ok(folder) = env.get_string(&folder) {
        horizon_client::android::set_shared_folder(String::from(folder).into());
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_HyperActivity_onStorage(
    env: jni::JNIEnv,
    _class: jni::objects::JClass,
    folder: jni::objects::JString,
) {
    Java_io_github_juanluci_starling_StarlingActivity_onStorage(env, _class, folder);
}

/// `StarlingActivity.nativeDocumentResult`: the launcher's file picker answered (request 4101).
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_StarlingActivity_nativeDocumentResult(
    env: jni::JNIEnv,
    activity: jni::objects::JObject,
    request: i32,
    result: i32,
    uri: jni::objects::JString,
) {
    horizon_client::ha_launcher::document_result(env, activity, request, result, uri);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_HyperActivity_nativeDocumentResult(
    env: jni::JNIEnv,
    activity: jni::objects::JObject,
    request: i32,
    result: i32,
    uri: jni::objects::JString,
) {
    Java_io_github_juanluci_starling_StarlingActivity_nativeDocumentResult(env, activity, request, result, uri);
}

/// `StarlingActivity.onImeHeight` (packaging/android/java), called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_StarlingActivity_onImeHeight(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    pixels: i32,
) {
    horizon_client::android::set_ime_height(pixels);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_HyperActivity_onImeHeight(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    pixels: i32,
) {
    Java_io_github_juanluci_starling_StarlingActivity_onImeHeight(_env, _class, pixels);
}

/// `StarlingActivity.onSafeInsets` (packaging/android/java), called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_StarlingActivity_onSafeInsets(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) {
    horizon_client::android::set_safe_insets([left, top, right, bottom]);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_HyperActivity_onSafeInsets(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) {
    Java_io_github_juanluci_starling_StarlingActivity_onSafeInsets(_env, _class, left, top, right, bottom);
}

/// `TextMirror.onMirrorEdit`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_TextMirror_onMirrorEdit(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    text: jni::objects::JString,
    cursor: i32,
    anchor: i32,
    generation: i32,
) {
    let Ok(text) = env.get_string(&text) else {
        return;
    };
    horizon_client::android::mirror_edit(String::from(text), cursor, anchor, generation);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_TextMirror_onMirrorEdit(
    env: jni::JNIEnv,
    class: jni::objects::JClass,
    text: jni::objects::JString,
    cursor: i32,
    anchor: i32,
    generation: i32,
) {
    Java_io_github_juanluci_starling_TextMirror_onMirrorEdit(env, class, text, cursor, anchor, generation);
}

/// `TextMirror.onMirrorAction`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_TextMirror_onMirrorAction(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    horizon_client::android::mirror_action();
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_TextMirror_onMirrorAction(
    env: *mut std::ffi::c_void,
    class: *mut std::ffi::c_void,
) {
    Java_io_github_juanluci_starling_TextMirror_onMirrorAction(env, class);
}

/// `TextMirror.onMirrorKey`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_TextMirror_onMirrorKey(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    code: i32,
) {
    horizon_client::android::mirror_key(code);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_TextMirror_onMirrorKey(
    env: *mut std::ffi::c_void,
    class: *mut std::ffi::c_void,
    code: i32,
) {
    Java_io_github_juanluci_starling_TextMirror_onMirrorKey(env, class, code);
}

/// `StarlingActivity.onPointerCaptureLost`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_StarlingActivity_onPointerCaptureLost(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    horizon_client::android::note_pointer_capture_lost();
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_HyperActivity_onPointerCaptureLost(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    Java_io_github_juanluci_starling_StarlingActivity_onPointerCaptureLost(_env, _class);
}

/// `StarlingActivity.capturePointer`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_StarlingActivity_capturePointer(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    capture: jni::sys::jboolean,
) {
    horizon_client::android::note_grab_state_changed(capture != 0);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_HyperActivity_capturePointer(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    capture: jni::sys::jboolean,
) {
    Java_io_github_juanluci_starling_StarlingActivity_capturePointer(_env, _class, capture);
}

/// `StarlingActivity.onGrabStateChanged`, called on the UI thread.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_StarlingActivity_onGrabStateChanged(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    grabbing: jni::sys::jboolean,
) {
    horizon_client::android::note_grab_state_changed(grabbing != 0);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperlauncher_android_HyperActivity_onGrabStateChanged(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    grabbing: jni::sys::jboolean,
) {
    Java_io_github_juanluci_starling_StarlingActivity_onGrabStateChanged(_env, _class, grabbing);
}

/// The system diagnostics window calls this on its worker, without starting the game.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_juanluci_starling_DiagnosticsActivity_makeReport(
    mut env: jni::JNIEnv,
    activity: jni::objects::JObject,
    private: jni::objects::JString,
    game: jni::objects::JString,
    export: jni::sys::jboolean,
) -> jni::sys::jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<String, String> {
            let private = std::path::PathBuf::from(String::from(
                env.get_string(&private).map_err(|e| e.to_string())?,
            ));
            let game = std::path::PathBuf::from(String::from(
                env.get_string(&game).map_err(|e| e.to_string())?,
            ));
            horizon_client::android::recovery_report(
                &mut env,
                &activity,
                &private,
                &game,
                export != 0,
            )
        },
    ))
    .unwrap_or_else(|_| Err("Diagnostic worker failed".into()));
    match result {
        Ok(text) => env
            .new_string(text)
            .map_or(std::ptr::null_mut(), |text| text.into_raw()),
        Err(error) => {
            let _ = env.throw_new("java/io/IOException", error);
            std::ptr::null_mut()
        }
    }
}

/// JNI bindings for `com.ashmeet.hyperbackend.game.platform.backend.HyperBackend`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_nativeSendMousePosition(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    x: f64,
    y: f64,
) {
    horizon_client::android::info(&format!("Starling: HyperBackend nativeSendMousePosition({x}, {y})"));
    horizon_client::android::inject_mouse_moved(x, y);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_nativeSendMouseMotion(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    dx: f32,
    dy: f32,
) {
    horizon_client::android::info(&format!("Starling: HyperBackend nativeSendMouseMotion({dx}, {dy})"));
    horizon_client::android::inject_mouse_motion(dx as f64, dy as f64);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_nativeSendMouseEvent(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    button: i32,
    state: i32,
    _mods: i32,
) {
    horizon_client::android::info(&format!("Starling: HyperBackend nativeSendMouseEvent(button={button}, state={state})"));
    horizon_client::android::inject_mouse_button(button, state != 0);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_nativeSendScrollEvent(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    x: f64,
    y: f64,
) {
    horizon_client::android::info(&format!("Starling: HyperBackend nativeSendScrollEvent({x}, {y})"));
    horizon_client::android::inject_mouse_wheel(x as f32, y as f32);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_nativeSendRawKeyEvent(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    key: i32,
    state: i32,
    _mods: i32,
    codepoint: jni::sys::jchar,
) -> jni::sys::jboolean {
    horizon_client::android::info(&format!("Starling: HyperBackend nativeSendRawKeyEvent(key={key}, state={state}, codepoint={codepoint})"));
    if state != 0 {
        if codepoint != 0 {
            let ch = char::from_u32(codepoint as u32).unwrap_or('\0');
            // Control characters (Enter, Backspace) are keys, not typed text.
            if !ch.is_control() {
                horizon_client::android::queue_typed_text(ch.to_string());
            }
        }
        match key {
            257 => horizon_client::android::mirror_action(), // Enter
            259 => horizon_client::android::mirror_key(67),  // Android KEYCODE_DEL
            _ => {}
        }
    }
    horizon_client::android::inject_key_event(key, state != 0);
    1
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_nativeSendBulkUnicodeEvent(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    text: jni::objects::JString,
    _mods: i32,
) {
    if let Ok(text) = env.get_string(&text) {
        let s = String::from(text);
        horizon_client::android::info(&format!("Starling: HyperBackend nativeSendBulkUnicodeEvent('{s}')"));
        horizon_client::android::queue_typed_text(s);
    }
}

/// `HyperBackend.surfaceCreated`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_surfaceCreated(
    _env: jni::JNIEnv,
    _class: jni::objects::JClass,
    _surface: jni::objects::JObject,
) {}

/// `HyperBackend.surfaceUpdated`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_surfaceUpdated(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {}

/// `HyperBackend.surfaceDestroyed`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_surfaceDestroyed(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {}

/// `HyperBackend.sendMousePosition`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_sendMousePosition(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {}

/// `HyperBackend.sendMouseEvent`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_sendMouseEvent(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _button: i32,
    _state: i32,
    _mods: i32,
) {}

/// `HyperBackend.sendKeyEvent` (key, state, mods, codepoint)
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_sendKeyEvent__IIIC(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _key: i32,
    _state: i32,
    _mods: i32,
    _codepoint: jni::sys::jchar,
) -> jni::sys::jboolean {
    0
}

/// `HyperBackend.sendKeyEvent` (key, state, mods)
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_sendKeyEvent__III(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _key: i32,
    _state: i32,
    _mods: i32,
) -> jni::sys::jboolean {
    0
}

/// `HyperBackend.sendKeyEvent` (key, state: boolean, mods)
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_sendKeyEvent__IIZI(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _key: i32,
    _state: jni::sys::jboolean,
    _mods: i32,
) -> jni::sys::jboolean {
    0
}

/// `HyperBackend.sendScrollEvent`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_sendScrollEvent(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _x: f64,
    _y: f64,
) {}

/// `HyperBackend.sendBulkUnicodeEvent`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_sendBulkUnicodeEvent(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    text: jni::objects::JString,
    _mods: i32,
) {
    if !text.is_null() {
        let _ = env.get_string(&text);
    }
}

/// `HyperBackend.setHovered`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_setHovered(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _hovered: jni::sys::jboolean,
) {}

/// `HyperBackend.setVisible`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_setVisible(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _visible: jni::sys::jboolean,
) {}

/// `HyperBackend.sendMouseMotion`
#[unsafe(no_mangle)]
extern "system" fn Java_com_ashmeet_hyperbackend_game_platform_backend_HyperBackend_sendMouseMotion(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _dx: f32,
    _dy: f32,
) {}
