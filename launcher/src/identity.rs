//! Repository-selected identity. An upstream build retains its original namespaces.
macro_rules! identity {
    ($($name:ident: $upstream:literal => $fork:literal),* $(,)?) => {$ (
        pub const $name: &str = if cfg!(horizon_fork_launcher) { $fork } else { $upstream };
    )*};
}
identity! {
    VERSION_PREFIX: "horizon-launcher " => "shine-launcher ",
    DESKTOP_ENTRY: "horizon-launcher.desktop" => "shine-launcher.desktop",
    WINDOW_TITLE: "Horizon" => "Shine Launcher",
    QUIT_LABEL: "Quit Horizon Launcher" => "Quit Shine Launcher",
    DISPLAY_NAME: "Horizon Launcher" => "Shine Launcher",
    EXECUTABLE: "horizon-launcher" => "shine-launcher",
    WINDOWS_EXECUTABLE: "horizon-launcher.exe" => "shine-launcher.exe",
    WINDOWS_EXECUTABLE_PREFIX: "horizon-launcher.exe." => "shine-launcher.exe.",
    APP_ID: "horizon-launcher" => "io.github.opme71448.shine.launcher",
    KEYCHAIN_SERVICE: "dev.playhorizon.launcher" => "io.github.opme71448.shine.launcher",
    LOCATION_FOLDER: "horizon-launcher-location" => "shine-launcher-location",
    LAUNCHER_FOLDER: "horizon-launcher" => "shine-launcher",
    GAME_FOLDER: "horizon" => "horizon",
    PUBLISHER: "Horizon" => "Opme71448",
    UNINSTALL_KEY: "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\HorizonLauncher" => "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ShineLauncher",
    INSTALL_KEY: "Software\\Horizon\\Launcher" => "Software\\Shine\\Launcher",
    REGISTRY_PARENT: "Software\\Horizon" => "Software\\Shine",
    UNINSTALL_PREFIX: "horizon-launcher-uninstall-" => "shine-launcher-uninstall-",
    SETUP_PREFIX: "horizon-launcher-setup" => "shine-launcher-setup",
    PROCESS_FILTER: "IMAGENAME eq horizon-launcher.exe" => "IMAGENAME eq shine-launcher.exe",
}

/// Product home used by the Windows installer's About link.
pub const ABOUT_URL: &str = if cfg!(horizon_fork_launcher) {
    horizon_addresses::FORK_LAUNCHER_ABOUT
} else {
    horizon_addresses::LAUNCHER_ABOUT
};

/// The complete launcher-owned suffix, not just a generic leaf selected by an override.
/// Uninstallation keeps the existing named-folder guard for relocated data as well.
pub fn owns_launcher_data_dir(path: &std::path::Path) -> bool {
    let mut actual = path.components().rev();
    std::path::Path::new(LAUNCHER_FOLDER)
        .components()
        .rev()
        .all(|expected| {
            actual.next().is_some_and(|component| {
                component
                    .as_os_str()
                    .eq_ignore_ascii_case(expected.as_os_str())
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn data_removal_requires_the_complete_owned_namespace() {
        let profile = Path::new("profile");
        assert!(owns_launcher_data_dir(&profile.join(LAUNCHER_FOLDER)));
        assert!(owns_launcher_data_dir(
            &profile.join(LAUNCHER_FOLDER.to_ascii_uppercase())
        ));
        let other = if cfg!(horizon_fork_launcher) {
            "horizon-launcher"
        } else {
            "shine-launcher"
        };
        for unowned in [
            other,
            "launcher",
            "unrelated/launcher",
            "not-shine-launcher/launcher",
        ] {
            assert!(!owns_launcher_data_dir(&profile.join(unowned)), "{unowned}");
        }
    }
}
