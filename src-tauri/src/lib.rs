// SmartInbox desktop shell.
// The window URL is set to https://smartinbox.me in tauri.conf.json
// (Tauri v2 loads it as an external WebviewUrl), so the app is a native
// window around the live site: logins, filtering, and updates all come
// from the site itself, no bundled frontend to keep in sync.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running SmartInbox desktop app");
}
