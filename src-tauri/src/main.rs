#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    appimage_gio_modules();
    mythix_launcher_lib::run();
}

/// Inside the AppImage, load GIO modules only from the AppImage itself.
///
/// The AppImage bundles the GLib of the machine it was built on, but GIO
/// still scans the host's module dir, so a newer host gvfs (built against a
/// newer GLib) fails to load with "undefined symbol: g_task_set_static_name".
/// GIO_MODULE_DIR replaces that default dir. The bundled dir keeps TLS
/// (glib-networking); only gvfs extras such as trash:// and network mounts
/// in file dialogs are left out. Must run before GTK/GIO start.
fn appimage_gio_modules() {
    use std::env;
    if env::var_os("GIO_MODULE_DIR").is_some() {
        return; // the user chose one
    }
    let Some(appdir) = env::var_os("APPDIR").filter(|_| env::var_os("APPIMAGE").is_some()) else {
        return;
    };
    let dir = std::path::Path::new(&appdir).join("usr/lib/x86_64-linux-gnu/gio/modules");
    if dir.is_dir() {
        // Single-threaded here: nothing else has started yet.
        env::set_var("GIO_MODULE_DIR", dir);
    }
}
