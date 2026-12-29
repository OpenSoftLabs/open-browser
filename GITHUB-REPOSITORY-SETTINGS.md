# GitHub repository settings — Open Browser

Use these settings when creating the repository under the `OpenSoftLabs` organization.

## General

| Setting | Value |
|---|---|
| Repository name | `open-browser` |
| Owner | `OpenSoftLabs` |
| Description | `Open Browser — A modern desktop and Android web browser developed by Open Soft.` |
| Website | Leave empty until the official project page is published |
| Visibility | Public |
| Initialize with README | No (upload the prepared project files) |
| Add `.gitignore` | No (keep the project's own ignore file if present; otherwise add a Rust/Android one) |
| Choose a license | Apache License 2.0 |

## Suggested topics

Add these repository topics:

`open-browser`, `opensoft`, `web-browser`, `browser`, `rust`, `wry`, `tao`, `webview2`, `android`, `kotlin`, `open-source`, `apache-2-0`

## Features

- Issues: Enable
- Discussions: Optional; enable when you want community support
- Projects: Optional
- Wiki: Disable if documentation will live in `opensoft-docs`
- Sponsorships: Disable unless Open Soft has a sponsorship program

## Branch and contribution settings

- Default branch: `main`
- Protect `main` when collaborators begin contributing.
- Require pull requests for changes from contributors.
- Consider requiring status checks after CI workflows are added.
- Add a `CONTRIBUTING.md` before accepting outside contributions.

## Files to include in the repository root

```text
README.md
LICENSE
NOTICE              # only if required for third-party notices
.gitignore
Cargo.toml
Cargo.lock
build.rs
src/
ui/
assets/
android/
installer/
```

Do not upload generated output or local-only folders such as:

```text
target/
android/.gradle/
android/**/build/
.idea/
.vscode/          # unless shared workspace settings are intentional
*.log
.env
.env.*
```

Do not commit signing keys, passwords, API tokens, private certificates, or personal browser profiles.

## Release recommendation

For the first public release:

- Tag: `v1.0.0`
- Release title: `Open Browser 1.0.0`
- Attach only tested, distributable build artifacts.
- State clearly which platforms and features are supported.
- Do not describe the project as stable unless the release has been tested on the intended platforms.

## Short About text

`A modern desktop and Android web browser developed by Open Soft, with a Rust-powered desktop shell and a clean dark interface.`
