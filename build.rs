fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/open-browser.ico");
        res.set("ProductName", "Open Browser");
        res.set("CompanyName", "Open Soft");
        res.set("FileDescription", "Open Browser — Browse Beyond Limits");
        res.set("LegalCopyright", "© 2026 Open Soft. All rights reserved.");
        res.set("OriginalFilename", "open-browser.exe");
        res.set("InternalName", "open-browser");
        if let Err(err) = res.compile() {
            println!("cargo:warning=Failed to embed Windows resources: {err}");
        }
    }
    println!("cargo:rerun-if-changed=assets/open-browser.ico");
    println!("cargo:rerun-if-changed=assets/logo.png");
    println!("cargo:rerun-if-changed=assets/logo-icon.png");
    println!("cargo:rerun-if-changed=ui/index.html");
    println!("cargo:rerun-if-changed=ui/styles.css");
    println!("cargo:rerun-if-changed=ui/app.js");
}
