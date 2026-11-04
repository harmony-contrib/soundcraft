//! Software updates, background check at startup, and startup prompt modal.

use crate::SoundApp;

#[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
use craft_update::dialog::{CheckResultDialog, CheckResultResponse};
#[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
use craft_update::updater::{Action, Status, Updater};

pub(crate) struct Runtime {
    #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
    updater: Updater,
    /// The desktop app turns the check at start on; tests and the web build leave it off.
    #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
    startup_check: bool,
    #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
    check_requested: bool,
    /// The check-result dialog (native) or the web build's notice is showing.
    manual_window_open: bool,
    #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
    result_dialog: CheckResultDialog,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
            updater: Updater::new(&crate::UPDATE_APP, env!("CARGO_PKG_VERSION")),
            #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
            startup_check: false,
            #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
            check_requested: false,
            manual_window_open: false,
            #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
            result_dialog: CheckResultDialog::new(&crate::UPDATE_APP, env!("CARGO_PKG_VERSION")),
        }
    }
}

impl SoundApp {
    /// Whether the app asks for a newer release when it starts (off until the desktop app turns it on).
    #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
    pub fn set_startup_update_check(&mut self, on: bool) {
        self.updates_rt.startup_check = on;
    }
}

pub(crate) fn check(app: &mut SoundApp) {
    #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
    {
        app.updates_rt.check_requested = true;
    }
    #[cfg(any(target_arch = "wasm32", target_env = "ohos"))]
    {
        app.updates_rt.manual_window_open = true;
    }
}

pub(crate) fn tick(app: &mut SoundApp, ctx: &egui::Context) {
    #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
    {
        let rt = &mut app.updates_rt;
        if std::mem::take(&mut rt.check_requested) {
            rt.updater.check_now(ctx);
            rt.manual_window_open = true;
        } else if rt.startup_check {
            rt.updater.check_at_start(ctx);
        }
        rt.updater.tick(ctx);
    }
    #[cfg(any(target_arch = "wasm32", target_env = "ohos"))]
    let _ = (app, ctx);
}

pub(crate) fn show(app: &mut SoundApp, ctx: &egui::Context) {
    #[cfg(all(not(target_arch = "wasm32"), not(target_env = "ohos")))]
    {
        // The restart helper is scheduled before the app closes, so no update starts over unsaved work or a take being recorded.
        let clean = !app.has_unsaved_changes() && !app.engine.transport.recording;
        match app.updates_rt.updater.show_if(ctx, clean) {
            Action::OpenUrl(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
            Action::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Action::None => {}
        }
        // Help ▸ Check for Updates shows its outcome in the shared result dialog until the user closes it.
        let rt = &mut app.updates_rt;
        if rt.manual_window_open {
            match rt.result_dialog.show(ctx, rt.updater.status()) {
                CheckResultResponse::Close => rt.manual_window_open = false,
                CheckResultResponse::CheckAgain => rt.updater.check_now(ctx),
                CheckResultResponse::None => {}
            }
            // A found update goes to the startup prompt, which takes over from the dialog.
            if matches!(rt.updater.status(), Status::Idle) {
                rt.manual_window_open = false;
            }
        }
        // Closing the dialog dismisses the outcome it showed.
        if !rt.manual_window_open {
            rt.updater.dismiss_status();
        }
    }

    #[cfg(any(target_arch = "wasm32", target_env = "ohos"))]
    if app.updates_rt.manual_window_open {
        let mut open = true;
        egui::Window::new("Check for Updates")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                #[cfg(target_arch = "wasm32")]
                ui.label("Update check is not supported in the web browser.");
                #[cfg(target_env = "ohos")]
                ui.label("Install OpenHarmony updates through your app distributor.");
            });
        app.updates_rt.manual_window_open = open;
    }
}
