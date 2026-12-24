# Installs the TEST copy of Pipnotch's Store package on this PC (not from the Store).
# Double-click Install.cmd (it runs this). Windows asks for admin once: that is needed to
# trust the test certificate (Local Machine > Trusted People), then the package installs.
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
  [Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $admin) {
  Start-Process powershell -Verb RunAs -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
  exit
}
try {
  Write-Host 'Trusting the Pipnotch test certificate...'
  Import-Certificate -FilePath "$here\pipnotch-test.cer" -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null
  $pkg = Get-ChildItem "$here\*_test.msix" | Select-Object -First 1
  Write-Host "Installing $($pkg.Name)..."
  Add-AppxPackage -Path $pkg.FullName -ForceApplicationShutdown
  Write-Host ''
  Write-Host 'Done. Open "Pipnotch - Dynamic Notch" from the Start menu.' -ForegroundColor Green
} catch {
  Write-Host "Install failed: $_" -ForegroundColor Red
}
Read-Host 'Press Enter to close'
