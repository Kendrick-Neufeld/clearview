//! What the package manager says a program is, for programs that do not say so
//! themselves.

use crate::process;
use std::process::Command;

/// Programs that run other programs. Their package describes the language or the
/// shell, which says nothing about what is being run.
const INTERPRETERS: [&str; 12] = [
    "python", "node", "bash", "sh", "dash", "zsh", "fish", "perl", "ruby", "java", "electron", "gjs",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The file name of the program that was asked about.
    pub program: String,
    pub name: String,
    pub description: String,
}

/// The package that the program a process is running came in. `None` when no
/// package owns it, or when neither pacman nor dpkg is on this machine.
pub fn of_process(pid: i32) -> Option<Package> {
    let path = program_path(pid)?;
    if is_interpreter(&path) {
        return None;
    }
    let (name, description) = from_pacman(&path).or_else(|| from_dpkg(&path))?;
    let program = path.rsplit('/').next()?.to_string();
    Some(Package { program, name, description })
}

fn from_pacman(path: &str) -> Option<(String, String)> {
    let name = run("pacman", &["-Qqo", "--", path])?.trim().to_string();
    let description = pacman_field(&run("pacman", &["-Qi", "--", &name])?)?;
    Some((name, description))
}

fn from_dpkg(path: &str) -> Option<(String, String)> {
    let owners = run("dpkg-query", &["-S", path])?;
    let owner = dpkg_owner(&owners)?;
    let description = run("dpkg-query", &["-W", "-f=${binary:Summary}", owner])?;
    // `libfoo:amd64` is the package `libfoo`, as anyone would say it.
    Some((owner.split(':').next()?.to_string(), description))
}

/// The executable, or for another user's process the path it was started with,
/// since only the first of those needs permission to read.
fn program_path(pid: i32) -> Option<String> {
    let path = match process::read_exe(pid) {
        Some(exe) => exe.to_str()?.to_string(),
        None => process::read_cmdline(pid).into_iter().next()?,
    };
    // Still running the old copy after an update, which is the same program.
    let path = path.strip_suffix(" (deleted)").unwrap_or(&path);
    path.starts_with('/').then(|| path.to_string())
}

/// `python3.14` and `electron37` are `python` and `electron`.
fn is_interpreter(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    INTERPRETERS.contains(&name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.'))
}

/// The output of a command that succeeded. The locale is pinned because the
/// field names are parsed, and an AppImage's own libraries are kept away from
/// the system's programs.
fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .env_remove("LD_LIBRARY_PATH")
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn pacman_field(info: &str) -> Option<String> {
    info.lines()
        .find_map(|l| l.strip_prefix("Description")?.trim_start().strip_prefix(':'))
        .map(|text| text.trim().to_string())
        .filter(|text| text != "None")
}

/// `libfoo:amd64, bar: /usr/bin/x` names two owners; either will do.
fn dpkg_owner(line: &str) -> Option<&str> {
    line.lines()
        .find(|l| !l.starts_with("diversion "))?
        .split_once(": ")?
        .0
        .split(',')
        .next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptions_are_read_from_either_package_manager() {
        let info = "Name            : hypridle\nDescription     : an idle daemon: for hyprland\nURL : x\n";
        assert_eq!(pacman_field(info).as_deref(), Some("an idle daemon: for hyprland"));
        assert_eq!(pacman_field("Description     : None\n"), None);
        assert_eq!(dpkg_owner("cups-daemon: /usr/sbin/cupsd\n"), Some("cups-daemon"));
        assert_eq!(dpkg_owner("libfoo:amd64, bar: /usr/bin/x\n"), Some("libfoo:amd64"));
        assert_eq!(
            dpkg_owner("diversion by dash from: /bin/sh\ndash: /bin/sh\n"),
            Some("dash")
        );
    }

    #[test]
    fn a_missing_package_manager_is_no_answer_rather_than_an_error() {
        assert_eq!(run("clearview-no-such-program", &[]), None);
    }

    #[test]
    fn a_script_is_not_described_as_its_language() {
        assert!(is_interpreter("/usr/bin/python3.14"));
        assert!(is_interpreter("/usr/lib/electron37/electron"));
        assert!(!is_interpreter("/usr/bin/shotwell"));
        assert!(!is_interpreter("/usr/bin/pipewire"));
    }
}
