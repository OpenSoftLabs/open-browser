fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/open-browser.ico");
        res.set("ProductName", "Open Browser Setup");
        res.set("CompanyName", "Open Soft");
        res.set("FileDescription", "Official Installer for Open Browser by Open Soft");
        res.set("LegalCopyright", "© 2026 Open Soft. All rights reserved.");
        res.set("OriginalFilename", "OpenBrowser-Setup-1.0.0.exe");
        res.set("InternalName", "open-browser-setup");
        if let Err(err) = res.compile() {
            println!("cargo:warning=Failed to embed installer resources: {err}");
        }
    }
    println!("cargo:rerun-if-changed=../target/release/open-browser.exe");
    println!("cargo:rerun-if-changed=../assets/open-browser.ico");
    println!("cargo:rerun-if-changed=../assets/logo.png");
    println!("cargo:rerun-if-changed=ui/index.html");
    println!("cargo:rerun-if-changed=ui/styles.css");
    println!("cargo:rerun-if-changed=ui/app.js");
}
