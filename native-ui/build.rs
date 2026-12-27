fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = tauri_winres::WindowsResource::new();
        res.set_icon("../src-tauri/icons/icon.ico");
        res.set("ProductName", "VoltOpt");
        res.set(
            "FileDescription",
            "VoltOpt — Offline Windows PC & Gaming Optimizer",
        );
        let _ = res.compile();
    }
}
