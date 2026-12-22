fn main() {
    glowingcat_rust_kit_build::compile_slint("ui/app.slint");
    // On Windows, the icon (Explorer, taskbar, title bar) and version info.
    glowingcat_rust_kit_build::windows_resources(
        "Glowing Cat Software Installer",
        "resources/icons/app_icon.ico",
    );
}
