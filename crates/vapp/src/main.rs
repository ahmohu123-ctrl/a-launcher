#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(feature = "desktop")]
    vapp::tauri_app::run();

    #[cfg(not(feature = "desktop"))]
    {
        eprintln!("Vertex was built without the `desktop` feature; build with --features desktop for the app window.");
        std::process::exit(1);
    }
}
