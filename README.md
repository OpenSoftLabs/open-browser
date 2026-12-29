# Open Browser

**Browse Beyond Limits.**

Open Browser is a browser project developed by **Open Soft**, featuring a dark graphite interface and a native desktop shell built with Rust. The repository also contains an Android application implementation.

> **Project version:** 1.0.0  
> **Publisher:** Open Soft  
> **License:** Apache License 2.0

## Overview

Open Browser brings browser navigation and everyday browsing tools into a focused interface. The desktop application uses **Rust**, ** tao**, and **Wry** to create its native window and embedded web views. Its interface is built with HTML, CSS, and JavaScript and is bundled into the application at compile time.

The repository also includes an Android application built with Kotlin and Android WebView.

## Project components

| Component | Technologies | Location |
|---|---|---|
| Desktop browser | Rust, Tao, Wry, HTML, CSS, JavaScript | `src/`, `ui/` |
| Android app | Kotlin, Android WebView, AndroidX | `android/` |
| Windows installer | Rust, Tao, Wry | `installer/` |
| Branding assets | PNG, ICO and other image assets | `assets/` |

## Desktop features

The desktop source currently includes:

- Multi-tab browsing, including tab duplication and pinning.
- Address bar navigation and configurable search engine selection.
- Back, forward, reload, and home navigation.
- Bookmarks and browsing history.
- Download tracking and access to the downloads folder.
- Per-tab zoom controls.
- Browser settings and appearance options.
- Internal browser pages for Home, Bookmarks, History, Downloads, Extensions, and Settings.
- WebView2 Developer Tools integration.
- A dark graphite interface and Windows 11 window styling.

The Extensions page currently exposes built-in browser tools, including the Open Shield privacy-control interface and Developer Tools. It should not be interpreted as support for third-party browser extensions.

## Android application

The `android/` directory contains a separate Android implementation with:

- Android WebView-based page rendering.
- Address bar and web search.
- Back, forward, reload, and home controls.
- Multiple tabs.
- Bookmarks and browsing history.
- Pull-to-refresh.
- HTTP and HTTPS link handling.

The Android app is a separate implementation; it does not share the Rust desktop browser engine.

## Requirements

### Desktop (Windows)

- Windows 10 or later.
- Rust toolchain (stable) with Cargo.
- Microsoft Edge WebView2 Runtime.
- Visual Studio Build Tools with the C++ build tools and Windows SDK.

### Android

- Android Studio.
- Android SDK.
- JDK 17.
- Android Gradle Plugin and Kotlin Gradle Plugin versions compatible with the project configuration.

## Build from source

### Desktop

From the repository root:

```powershell
cargo build --release
```

The executable is generated under:

```text
target/release/open-browser.exe
```

Run the development build with:

```powershell
cargo run
```

### Android

Open the `android/` directory in Android Studio and allow Gradle to sync.

To build a release APK from PowerShell, use:

```powershell
cd android
.\build-apk.ps1
```

The script expects an Android SDK installation and a working Gradle environment.

## Data and downloads

The desktop application stores its browser data under the operating system's application-data directory in:

```text
OpenSoft/OpenBrowser/
```

The WebView profile is stored in the browser data directory. Downloads are saved to the user's Downloads directory when available.

## Repository structure

```text
.
├── android/        # Android application
├── assets/         # Application icons and branding assets
├── installer/      # Desktop installer source
├── src/            # Rust desktop application
├── ui/             # Desktop browser interface
├── build.rs        # Windows resource/build configuration
├── Cargo.toml      # Rust package manifest
└── Cargo.lock      # Locked Rust dependency versions
```

## License

Open Browser is distributed under the **Apache License, Version 2.0**. See the [`LICENSE`](LICENSE) file for the complete license text.

Unless a file states otherwise, project contributions are provided under the same license. Third-party dependencies and assets may be subject to their own licenses and notices; consult their respective sources before redistribution.

## Copyright

Copyright 2026 Open Soft.

---

**Open Soft**  
*Building software. Shaping the future.*
