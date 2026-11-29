use crate::Reach;

const TOOLTIP_UNITS: usize = 127;
const SECONDS_PER_MINUTE: u64 = 60;
const MINUTES_PER_HOUR: u64 = 60;

impl Reach {
    pub fn promise(&self) -> String {
        match self {
            Reach::ThisPc => {
                "Finishes your sentences as you type, on this PC. Your text never leaves it.".into()
            }
            Reach::Server(host) => format!(
                "Finishes your sentences as you type, using the server at {host}. The text before the caret is sent there."
            ),
        }
    }

    pub fn footer(&self) -> String {
        match self {
            Reach::ThisPc => "Runs on this PC. Your text never leaves it.".into(),
            Reach::Server(host) => format!("Sends the text before the caret to {host}."),
        }
    }

    pub fn tooltip(&self) -> String {
        let full = match self {
            Reach::ThisPc => "Pith \u{b7} local only, your text stays on this PC".to_string(),
            Reach::Server(host) => format!("Pith \u{b7} sends text to {host}"),
        };
        if full.encode_utf16().count() <= TOOLTIP_UNITS {
            return full;
        }
        let mut shown = String::new();
        for c in full.chars() {
            if shown.encode_utf16().count() + c.len_utf16() + 1 > TOOLTIP_UNITS {
                break;
            }
            shown.push(c);
        }
        shown.push('\u{2026}');
        shown
    }
}

pub fn duration(seconds: u64, number: impl Fn(u64) -> String) -> String {
    let minutes = seconds / SECONDS_PER_MINUTE;
    match (minutes / MINUTES_PER_HOUR, minutes % MINUTES_PER_HOUR) {
        (0, 0) if seconds == 0 => format!("{} min", number(0)),
        (0, 0) => format!("< {} min", number(1)),
        (0, minutes) => format!("{} min", number(minutes)),
        (hours, 0) => format!("{} h", number(hours)),
        (hours, minutes) => format!("{} h {} min", number(hours), number(minutes)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(host: &str) -> Reach {
        Reach::Server(host.into())
    }

    #[test]
    fn server_copy_names_the_host_and_never_claims_local() {
        let reach = server("api.example.com");
        for text in [reach.promise(), reach.footer(), reach.tooltip()] {
            assert!(text.contains("api.example.com"), "{text}");
            assert!(!text.contains("never leaves"), "{text}");
            assert!(!text.contains("stays on this PC"), "{text}");
        }
    }

    #[test]
    fn a_long_host_is_cut_to_fit_the_tray_tooltip() {
        for host in [
            "a".repeat(253),
            "\u{1f600}".repeat(120),
            "\u{4e2d}".repeat(200),
        ] {
            let text = server(&host).tooltip();
            assert!(text.encode_utf16().count() <= TOOLTIP_UNITS, "{text}");
            assert!(text.ends_with('\u{2026}'));
        }
    }

    #[test]
    fn durations_round_down_to_whole_minutes() {
        let plain = |value: u64| value.to_string();
        for (seconds, label) in [
            (0, "0 min"),
            (1, "< 1 min"),
            (59, "< 1 min"),
            (60, "1 min"),
            (3_599, "59 min"),
            (3_600, "1 h"),
            (3_660, "1 h 1 min"),
            (90_000, "25 h"),
        ] {
            assert_eq!(duration(seconds, plain), label, "{seconds}");
        }
    }
}
