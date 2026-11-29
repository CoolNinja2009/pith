use pith_core::{Model, Preferences, Standing};

use super::App;
use crate::host::{Shown, Tray};

pub(super) struct Shell {
    tray: Option<Tray>,
    shown: Option<Shown>,
    pub(super) standing: Standing,
    reported: Option<String>,
    pub(super) auto_paused: Vec<String>,
    pub(super) welcome_due: bool,
}

impl Shell {
    pub(super) fn new(tray: Option<Tray>, notice: Option<String>) -> Self {
        Self {
            tray,
            shown: None,
            standing: Standing::new(notice),
            reported: None,
            auto_paused: Vec::new(),
            welcome_due: false,
        }
    }

    pub(super) fn has_tray(&self) -> bool {
        self.tray.is_some()
    }

    pub(super) fn set_tray(&mut self, tray: Tray) {
        self.tray = Some(tray);
    }

    pub(super) fn set_model(&mut self, model: Model) {
        if model == Model::Ready {
            self.reported = None;
        }
        self.standing.set_model(model);
    }

    pub(super) fn is_new_failure(&mut self, error: &str) -> bool {
        let fresh = self.reported.as_deref() != Some(error);
        if fresh {
            self.reported = Some(error.to_string());
        }
        fresh
    }

    pub(super) fn show(&mut self, prefs: &Preferences) {
        let Some(tray) = &self.tray else { return };
        let shown = Shown {
            view: self.standing.tray_view(prefs),
            auto_paused: self.auto_paused.clone(),
        };
        if self.shown.as_ref() == Some(&shown) {
            return;
        }
        tray.show(shown.clone());
        self.shown = Some(shown);
    }
}

impl App {
    pub(super) fn refresh(&mut self) {
        self.shell.show(&self.prefs);
    }
}
