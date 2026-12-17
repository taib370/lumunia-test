// Puts the Lumunia icon inside lumunia.exe (the icon you see in Windows Explorer)
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/lumunia.ico");
        res.compile().expect("could not add the icon");
    }
}
