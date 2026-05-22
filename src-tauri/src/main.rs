// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // When Claude Code invokes `bar statusline`, run the statusline bridge and
    // exit before starting the GUI.
    if std::env::args().any(|arg| arg == "statusline") {
        bar_lib::statusline::run();
        return;
    }

    // WebKitGTK's DMABUF renderer crashes the Wayland connection on some
    // compositors (GDK "Error 71 Protocol error"). Disabling it lets the app
    // run natively on Wayland. No-op on X11; only relevant on Linux.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    bar_lib::run();
}
