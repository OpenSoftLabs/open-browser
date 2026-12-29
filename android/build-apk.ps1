$ErrorActionPreference = "Stop"

Write-Host "Checking Android SDK..." -ForegroundColor Cyan
if (-not $env:ANDROID_HOME -and -not $env:ANDROID_SDK_ROOT) {
    $defaultSdk = "$env:LOCALAPPDATA\Android\Sdk"
    if (Test-Path $defaultSdk) {
        $env:ANDROID_HOME = $defaultSdk
        $env:ANDROID_SDK_ROOT = $defaultSdk
    } else {
        Write-Host "Android SDK not found!" -ForegroundColor Red
        Write-Host "Install Android Studio from https://developer.android.com/studio"
        Write-Host "Then open 'd:\Open Browser\android' in Android Studio or re-run this script."
        exit 1
    }
}

Push-Location $PSScriptRoot
if (Test-Path ".\gradlew.bat") {
    .\gradlew.bat assembleRelease
} else {
    gradle assembleRelease
}
Pop-Location

$apk = Get-ChildItem "$PSScriptRoot\app\build\outputs\apk\release\*.apk" -ErrorAction SilentlyContinue | Select-Object -First 1
if ($apk) {
    New-Item -ItemType Directory -Force -Path "$PSScriptRoot\..\dist" | Out-Null
    Copy-Item $apk.FullName "$PSScriptRoot\..\dist\OpenBrowser-1.0.0.apk" -Force
    Write-Host "APK Ready: d:\Open Browser\dist\OpenBrowser-1.0.0.apk" -ForegroundColor Green
}
