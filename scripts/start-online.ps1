<#
.SYNOPSIS
    Starts PulseHook (web server, queue worker, scheduler) and exposes it over HTTPS via Cloudflare Quick Tunnel.
#>
$ErrorActionPreference = "Stop"

$env:Path = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.laravel\bin;$env:USERPROFILE\.cloudflared\bin;" + `
    [Environment]::GetEnvironmentVariable("Path", "User") + ";" + `
    [Environment]::GetEnvironmentVariable("Path", "Machine")

$binary = Join-Path $PSScriptRoot "..\target\debug\pulsehook.exe"
if (-not (Test-Path $binary)) {
    Write-Host "Building PulseHook binary..." -ForegroundColor Cyan
    cargo build
}

Write-Host "Starting PulseHook server, queue worker, and scheduler..." -ForegroundColor Green
$server = Start-Process -FilePath $binary -ArgumentList "serve" -PassThru -NoNewWindow
$worker = Start-Process -FilePath $binary -ArgumentList "queue:work", "--sleep=3" -PassThru -NoNewWindow
$scheduler = Start-Process -FilePath $binary -ArgumentList "schedule:work" -PassThru -NoNewWindow

try {
    Write-Host "Opening Cloudflare Quick Tunnel to http://127.0.0.1:8000 ..." -ForegroundColor Cyan
    Write-Host "Tip: Copy the https://*.trycloudflare.com URL below into APP_URL in .env if you want Webhook Catcher URLs to match." -ForegroundColor Yellow
    cloudflared tunnel --url http://127.0.0.1:8000 --no-autoupdate
} finally {
    Write-Host "Stopping PulseHook background processes..." -ForegroundColor Yellow
    foreach ($proc in @($server, $worker, $scheduler)) {
        if ($proc -and -not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        }
    }
}
