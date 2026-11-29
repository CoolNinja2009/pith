use pith_core::{Config, Counts, ForegroundApp, Model, Preferences, SkipReason, TrayView, log};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{IsDialogMessageW, MSG};
use windows::core::w;

use super::stats::Records;
use super::{App, Options, Start};
use crate::field::foreground::Foreground;
use crate::onboarding::{Event as OnboardingEvent, Onboarding, Outcome};
use crate::settings::{Overview, SettingsWindow, StyleLine};
use crate::system::appearance::Appearance;
use crate::system::registry;
use crate::system::rival;
use crate::system::update::Update;
use crate::tray::{Tray, TrayEvent, TrayFace};
use crate::ui::confirm_warning;

pub struct Presenter {
    tray: Option<Tray>,
    settings: Option<SettingsWindow>,
    onboarding: Option<Onboarding>,
    foreground: Foreground,
    records: Records,
    model: Model,
    skip: Option<SkipReason>,
    notice: Option<String>,
    update: Update,
    appearance: Appearance,
    style: Vec<StyleLine>,
}

impl Presenter {
    pub fn new(config: &Config, options: &Options, appearance: Appearance) -> Self {
        let tray = if options.tray {
            Tray::create(config.enabled, &config.reach(), &appearance)
        } else {
            None
        };
        let onboarding = match &options.start {
            Start::Onboarding(marker) => Onboarding::create(marker.clone(), true, &config.reach())
                .map_err(|error| log(&format!("welcome window failed: {error}")))
                .ok(),
            Start::Tray | Start::Home => None,
        };
        Self {
            tray,
            settings: None,
            onboarding,
            foreground: Foreground::default(),
            records: Records::open(options.data_dir.as_deref()),
            model: Model::Loading,
            skip: None,
            notice: options.notice.clone(),
            update: Update::default(),
            appearance,
            style: Vec::new(),
        }
    }

    pub fn set_model(&mut self, model: Model) {
        self.model = model;
    }

    pub fn set_style(&mut self, style: Vec<StyleLine>) {
        self.style = style;
    }

    pub fn recorded(&self) -> Counts {
        self.records.total()
    }

    pub fn set_appearance(&mut self, appearance: Appearance, prefs: &Preferences) {
        self.appearance = appearance;
        self.show_tray(prefs, self.foreground_view(prefs));
    }

    pub fn update(&self) -> &Update {
        &self.update
    }

    pub fn set_update(&mut self, update: Update) {
        self.update = update;
    }

    pub fn set_skip(&mut self, skip: Option<SkipReason>) {
        self.skip = skip;
    }

    pub fn set_auto_paused(&self, apps: &[String]) {
        if let Some(tray) = &self.tray {
            tray.set_auto_paused(apps);
        }
    }

    pub fn onboard(&mut self, event: OnboardingEvent) {
        if let Some(onboarding) = &mut self.onboarding {
            onboarding.event(event);
        }
    }

    pub fn finish_onboarding(&mut self, prefs: &Preferences) {
        let Some(onboarding) = &mut self.onboarding else {
            return;
        };
        if onboarding.poll() == Outcome::Pending {
            return;
        }
        self.onboarding = None;
        if let Some(tray) = &self.tray {
            tray.balloon("Pith", "Pith is running in the tray");
        }
        self.open_settings(prefs);
    }

    pub fn handles_dialog(&self, message: &MSG) -> bool {
        self.settings
            .as_ref()
            .is_some_and(|window| unsafe { IsDialogMessageW(window.hwnd(), message) }.as_bool())
    }

    pub fn next_tray_event(&self) -> Option<TrayEvent> {
        self.tray.as_ref().and_then(Tray::poll)
    }

    pub fn foreground_app(&self) -> Option<String> {
        self.foreground.app().map(str::to_string)
    }

    pub fn poll(&mut self, prefs: &Preferences) {
        if self.tray.is_some() {
            self.foreground.poll();
            self.refresh(prefs);
        }
    }

    pub fn refresh(&self, prefs: &Preferences) {
        let app = self.foreground_view(prefs);
        self.show_settings(prefs, app.clone());
        self.show_tray(prefs, app);
    }

    pub fn refresh_settings(&self, prefs: &Preferences) {
        self.show_settings(prefs, self.foreground_view(prefs));
    }

    fn show_settings(&self, prefs: &Preferences, app: Option<ForegroundApp>) {
        if let Some(window) = self.settings.as_ref().filter(|window| window.is_open()) {
            window.refresh(prefs.saved(), &self.overview(prefs, app));
        }
    }

    fn show_tray(&self, prefs: &Preferences, app: Option<ForegroundApp>) {
        let Some(tray) = &self.tray else { return };
        tray.show(TrayFace {
            view: TrayView {
                status: self.status_line(prefs),
                active: prefs.enabled(),
                pause: prefs.shown_pause(),
                foreground: app,
            },
            taskbar: self.appearance.taskbar,
            icon_px: self.appearance.icon_px,
            update: self.update.clone(),
        });
    }

    fn status_line(&self, prefs: &Preferences) -> String {
        prefs.status_line(&self.model, self.skip, self.notice.as_deref())
    }

    fn foreground_view(&self, prefs: &Preferences) -> Option<ForegroundApp> {
        self.foreground.app().map(|name| prefs.foreground_app(name))
    }

    fn overview(&self, prefs: &Preferences, app: Option<ForegroundApp>) -> Overview {
        Overview {
            status: self.status_line(prefs),
            stats: self.records.view(),
            pause: prefs.shown_pause(),
            app,
            start_with_windows: registry::start_with_windows(),
            style: self.style.clone(),
        }
    }

    pub fn record_stats(&mut self, counts: Counts, prefs: &Preferences) {
        if self.records.record(counts) {
            self.refresh_settings(prefs);
        }
        self.records.flush_due();
    }

    pub fn reset_stats(&mut self, prefs: &Preferences) {
        self.records.reset();
        self.refresh_settings(prefs);
    }

    pub fn flush_stats(&mut self) {
        self.records.flush();
    }

    pub fn open_settings(&mut self, prefs: &Preferences) {
        if let Some(window) = self.settings.as_ref().filter(|window| window.is_open()) {
            window.show();
            window.set_rival(rival::detect());
            return;
        }
        match SettingsWindow::open(
            prefs.saved(),
            prefs.recommended(),
            &self.overview(prefs, self.foreground_view(prefs)),
        ) {
            Ok(window) => {
                window.show();
                window.set_rival(rival::detect());
                self.settings = Some(window);
            }
            Err(error) => log(&format!("settings window failed: {error}")),
        }
    }

    pub fn close_settings(&mut self) {
        self.settings = None;
    }

    fn settings_owner(&self) -> Option<HWND> {
        self.settings.as_ref().map(SettingsWindow::hwnd)
    }

    pub fn confirm_delete(&self) -> bool {
        confirm_warning(
            self.settings_owner(),
            w!("Delete model and data"),
            w!(
                "Delete the downloaded model and the local data of Pith from this PC, then close Pith? Your settings are kept. The model downloads again the next time Pith starts."
            ),
        )
    }

    pub fn confirm_forget_style(&self) -> bool {
        confirm_warning(
            self.settings_owner(),
            w!("Forget my style"),
            w!("Forget every sentence Pith learned from you? This cannot be undone."),
        )
    }
}

impl App {
    pub(super) fn refresh(&self) {
        self.presenter.refresh(&self.prefs);
    }
}
