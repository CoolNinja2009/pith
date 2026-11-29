use crate::apps::app_name;

const MIN_ID_DOTS: usize = 2;
const SNAP_PREFIX: &str = "snap.";

const ALIASES: &[(&str, &str)] = &[
    ("org.mozilla.firefox", "firefox"),
    ("org.mozilla.Thunderbird", "thunderbird"),
    ("io.gitlab.librewolf-community", "librewolf"),
    ("org.torproject.torbrowser-launcher", "tor-browser"),
    ("com.github.micahflee.torbrowser-launcher", "tor-browser"),
    ("snap.firefox", "firefox"),
    ("snap.thunderbird", "thunderbird"),
    ("snap.keepassxc", "keepassxc"),
    ("snap.bitwarden", "bitwarden"),
    ("snap.code", "code"),
    ("snap.codium", "codium"),
    ("snap.pycharm-community", "pycharm"),
    ("snap.intellij-idea-community", "idea"),
    ("com.1password.1Password", "1password"),
    ("com.bitwarden.desktop", "bitwarden"),
    ("org.keepassxc.KeePassXC", "keepassxc"),
    ("in.enpass.Enpass", "enpass"),
    ("org.gnome.World.Secrets", "keepass"),
    ("me.proton.Pass", "bitwarden"),
    ("org.gnome.seahorse.Application", "seahorse"),
    ("org.gnome.Console", "kgx"),
    ("org.gnome.Terminal", "gnome-terminal-server"),
    ("org.gnome.Ptyxis", "ptyxis"),
    ("app.devsuite.Ptyxis", "ptyxis"),
    ("org.kde.konsole", "konsole"),
    ("org.kde.yakuake", "yakuake"),
    ("org.wezfurlong.wezterm", "wezterm"),
    ("org.alacritty.Alacritty", "alacritty"),
    ("io.alacritty.Alacritty", "alacritty"),
    ("net.kovidgoyal.kitty", "kitty"),
    ("com.mitchellh.ghostty", "ghostty"),
    ("com.gexperts.Tilix", "tilix"),
    ("org.xfce.Terminal", "xfce4-terminal"),
    ("com.visualstudio.code", "code"),
    ("com.visualstudio.code-oss", "code-oss"),
    ("com.vscodium.codium", "codium"),
    ("dev.zed.Zed", "zed"),
    ("com.jetbrains.IntelliJ-IDEA-Community", "idea"),
    ("com.jetbrains.IntelliJ-IDEA-Ultimate", "idea"),
    ("com.jetbrains.PyCharm-Community", "pycharm"),
    ("com.jetbrains.PyCharm-Professional", "pycharm"),
    ("com.jetbrains.WebStorm", "webstorm"),
    ("com.jetbrains.CLion", "clion"),
    ("com.jetbrains.GoLand", "goland"),
    ("com.jetbrains.Rider", "rider"),
];

pub fn alias_of(id: &str) -> Option<&'static str> {
    ALIASES
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(id))
        .map(|(_, alias)| *alias)
}

pub fn is_unlisted_id(app: &str) -> bool {
    let name = app_name(app);
    (name.starts_with(SNAP_PREFIX) || name.matches('.').count() >= MIN_ID_DOTS)
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && alias_of(name).is_none()
}
