//! Settings > Default app: add vcGALLERY to File Explorer's "Open with"
//! list and jump to Windows Settings > Default apps.
//!
//! `default-app-mode` on the Slint side: 0 = not registered, 1 = registered.

use std::thread;

use crate::app::{post, App};

impl App {
    /// Push the current "Open with" state to the Settings page.
    pub fn refresh_default_app(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let registered = std::env::current_exe().is_ok_and(|exe| self.platform.open_with_registered(&exe));
        ui.set_default_app_mode(i32::from(registered));
    }

    pub fn open_with_add(&self) {
        let platform = self.platform;
        thread::spawn(move || {
            let result = std::env::current_exe()
                .map_err(anyhow::Error::from)
                .and_then(|exe| platform.register_open_with(&exe));
            post(move |app| {
                if let Err(e) = result {
                    app.show_error(format!("Couldn't add vcGALLERY to Open with: {e:#}"));
                }
                app.refresh_default_app();
            });
        });
    }

    pub fn open_with_remove(&self) {
        let platform = self.platform;
        thread::spawn(move || {
            platform.unregister_open_with();
            post(|app| app.refresh_default_app());
        });
    }

    pub fn choose_default_apps(&self) {
        let platform = self.platform;
        thread::spawn(move || {
            if let Err(e) = platform.open_default_apps_settings() {
                post(move |app| app.show_error(format!("Couldn't open Windows Settings: {e:#}")));
            }
        });
    }
}
