//! One plain sentence on what a program is for.
//!
//! Written here for the background programs most desktops run, because those are
//! the names nobody recognises and their own descriptions assume you already do:
//! WirePlumber calls itself a "session / policy manager implementation for
//! PipeWire".

/// What we know about an app by its grouping id.
pub fn builtin(id: &str) -> Option<&'static str> {
    let id = id.to_lowercase();
    // `dbus-:1.18-org.a11y.atspi.Registry`: the number is different every time.
    let id = match id.strip_prefix("dbus-:") {
        Some(rest) => rest.split_once('-').map_or(rest, |(_, name)| name),
        None => &id,
    };
    Some(match id {
        "kernel" => "The core of the operating system. It runs the hardware and shares it out between programs.",

        // The desktop
        "hyprland" | "sway" | "river" | "niri" | "weston" =>
            "Draws your desktop and arranges every window on it.",
        "start-hyprland" => "Starts your desktop and restarts it if it crashes.",
        "qs" | "quickshell" => "Draws the bars, launcher and widgets on your desktop.",
        "waybar" => "Draws the bar on your desktop.",
        "gnome-shell" | "plasmashell" => "Draws your desktop: the panels, the launcher and the background.",
        "org.freedesktop.xwayland" | "xwayland" =>
            "Lets older programs, written for the X11 display system, run on a modern desktop.",
        "xorg" => "Draws windows on the screen and passes them your keyboard and mouse.",
        "hypridle" | "swayidle" => "Notices when you step away, then dims, locks or sleeps the computer.",
        "hyprsunset" | "gammastep" | "wlsunset" => "Makes the screen warmer in the evening.",
        "wl-paste" => "Watches the clipboard, so that what you copy can be remembered.",
        "ydotool" | "ydotoold" => "Lets other programs type and click on your behalf.",
        "cava" => "Draws moving bars that follow your music.",

        // Sound
        "pipewire" => "Carries sound and video between your programs, speakers, microphone and camera.",
        "pipewire-pulse" => "Lets programs written for PulseAudio play sound through PipeWire.",
        "wireplumber" => "Decides which speaker or microphone each program uses.",
        "pulseaudio" => "Carries sound between your programs, speakers and microphone.",
        "rtkit-daemon" => "Lets sound programs run ahead of others, so audio does not crackle.",

        // How programs reach each other and the desktop
        "dbus-broker" | "dbus" | "dbus-daemon" => "Passes messages between programs. Nearly everything relies on it.",
        "xdg-desktop-portal" =>
            "Lets programs ask for things like opening a file or sharing your screen, with your say-so.",
        "xdg-desktop-portal-hyprland" | "xdg-desktop-portal-gtk" | "xdg-desktop-portal-gnome"
        | "xdg-desktop-portal-wlr" | "plasma-xdg-desktop-portal-kde" | "xdg-desktop-portal-kde" =>
            "Shows the file pickers and screen-sharing prompts that programs ask for.",
        "xdg-document-portal" => "Gives sandboxed programs only the files you choose.",
        "xdg-permission-store" => "Remembers what you have allowed sandboxed programs to do.",
        "at-spi-dbus-bus" | "org.a11y.atspi.registry" =>
            "Lets screen readers and other accessibility tools see what is on screen.",
        "dconf" => "Stores the settings of desktop programs.",
        "gnome-keyring-daemon" => "Keeps your saved passwords locked until you sign in.",
        "geoclue" | "geoclue-demo-agent" => "Tells programs roughly where you are, for weather or night colours.",

        // Signing in and permissions
        "sddm" | "gdm" | "lightdm" => "Shows the sign-in screen.",
        "sddm-helper" | "(sd-pam)" => "Keeps your sign-in open while you use the computer.",
        "polkit" => "Asks for your password when a program needs administrator rights.",

        // System services
        "systemd" => "Starts everything else and keeps it running.",
        "systemd-journald" => "Keeps the system's log.",
        "systemd-logind" => "Tracks who is signed in, and handles the power button and the lid.",
        "systemd-resolved" => "Looks up the addresses of websites.",
        "systemd-timesyncd" => "Keeps the clock right.",
        "systemd-udevd" => "Notices hardware being plugged in and sets it up.",
        "systemd-userdbd" => "Answers questions about user accounts.",
        "networkmanager" => "Connects you to Wi-Fi and wired networks.",
        "wpa_supplicant" | "iwd" => "Handles the password and encryption of your Wi-Fi.",
        "bluetooth" => "Connects Bluetooth devices.",
        "avahi-daemon" => "Finds printers and other devices on your network.",
        "cups" => "Handles printing.",
        "udisks2" => "Lets you open USB sticks and other drives.",
        "upower" => "Reports the battery level.",
        "power-profiles-daemon" => "Switches between power saving and performance.",
        "switcheroo-control" => "Lets programs choose which graphics card to use.",
        "nvidia-powerd" => "Shares power between the processor and the NVIDIA card.",
        "ananicy-cpp" => "Gives the programs you are using priority over background ones.",
        "docker" => "Runs programs in containers, each kept apart from the rest of the system.",
        "containerd" => "Does the running of containers on Docker's behalf.",

        // Programs named after what runs them, or after what they came with
        "bash" | "zsh" | "fish" | "sh" => "Runs commands and scripts, usually from a terminal.",
        "python3" | "python" =>
            "Runs a program written in Python. Click it under Processes to see which.",
        "node" => "Runs a program written in JavaScript. Click it under Processes to see which.",
        "chrome_crashpad_handler" | "crashpad_handler" | "crashhelper" =>
            "Waits to report a crash of the app that started it. Normally idle.",
        "pv-adverb" | "srt-bwrap" | "srt-client-container" | "srt-logger"
        | "x86_64-linux-gnu-srt-launcher-service" =>
            "Part of what Steam uses to run games the same way on every Linux system.",

        "clearview-collector" => "Records the history shown on Clearview's Performance tab.",
        _ => return None,
    })
}

/// A package's description, as said of one program in it. Packages carry helpers
/// too, and a crash reporter is not "a fast, private web browser".
pub fn from_package(program: &str, package: &str, text: &str) -> Option<String> {
    let text = sentence(text)?;
    Some(if package.eq_ignore_ascii_case(program) {
        text
    } else {
        format!("Part of the {package} package. {text}")
    })
}

/// Makes someone else's description sit alongside ours: a capital to start and a
/// full stop to finish.
pub fn sentence(text: &str) -> Option<String> {
    let text = text.trim();
    let mut rest = text.chars();
    let first = rest.next()?;
    let stop = if text.ends_with(['.', '!', '?']) { "" } else { "." };
    Some(format!("{}{}{stop}", first.to_uppercase(), rest.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_match_whatever_their_case() {
        assert!(builtin("Hyprland").is_some());
        assert_eq!(builtin("NetworkManager"), builtin("networkmanager"));
        assert_eq!(builtin("some-program"), None);
    }

    #[test]
    fn a_bus_activated_name_matches_whatever_number_it_was_given() {
        assert!(builtin("dbus-:1.18-org.a11y.atspi.Registry").is_some());
        assert_eq!(builtin("dbus-:1.2-org.a11y.atspi.Registry"), builtin("at-spi-dbus-bus"));
    }

    #[test]
    fn a_helper_is_not_described_as_the_whole_package() {
        assert_eq!(from_package("cava", "cava", "a visualizer").as_deref(), Some("A visualizer."));
        assert_eq!(
            from_package("nmcli", "networkmanager", "Connection manager").as_deref(),
            Some("Part of the networkmanager package. Connection manager.")
        );
    }

    #[test]
    fn borrowed_descriptions_become_sentences() {
        assert_eq!(sentence("a tiling compositor").as_deref(), Some("A tiling compositor."));
        assert_eq!(sentence("Automation tool (no X!)").as_deref(), Some("Automation tool (no X!)."));
        assert_eq!(sentence("Already done.").as_deref(), Some("Already done."));
        assert_eq!(sentence("  "), None);
    }
}
