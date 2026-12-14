// free signals: https://194-242-56-10.sslip.io/m/gh
fn main() {
    for icon_path in [
        "icons/32x32.png",
        "icons/128x128.png",
        "icons/128x128@2x.png",
        "icons/icon.icns",
        "icons/icon.ico",
    ] {
        println!("cargo:rerun-if-changed={icon_path}");
    }

    tauri_build::build()
}
