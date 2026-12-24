# Builds Pipnotch's Microsoft Store package (run by .github/workflows/build.yml after `npx tauri build`).
#
# Output in store\out\ (uploaded as the artifact "pipnotch-msix"):
#   Pipnotch_<ver>_x64.msix            UNSIGNED: upload this one to Partner Center (the Store signs it).
#   test\Pipnotch_<ver>_x64_test.msix  same package, signed with a throw-away test certificate,
#   test\pipnotch-test.cer             ...that certificate (public part only, no private key kept),
#   test\Install.cmd + Install-Pipnotch-Test.ps1 + README.txt   to install it on your own PC.
# Uses only Microsoft's own tools from the runner's Windows SDK: makepri, makeappx, signtool.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$store = $PSScriptRoot

# Store versions need 4 parts, the last one 0: 0.1.7 -> 0.1.7.0
$ver = (Get-Content "$root\src-tauri\tauri.conf.json" -Raw | ConvertFrom-Json).version + '.0'
Write-Host "Pipnotch MSIX version $ver"

# Newest Windows SDK that has makeappx (x64).
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
  Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1 | ForEach-Object { $_.DirectoryName }
if (-not $sdk) { throw 'Windows SDK (makeappx.exe) not found on this runner' }
Write-Host "SDK tools: $sdk"
function Run($exe, [string[]]$a) {
  & "$sdk\$exe" @a
  if ($LASTEXITCODE -ne 0) { throw "$exe failed ($LASTEXITCODE)" }
}

# 1. Package folder: exe + manifest + logos.
$out = "$store\out"; $layout = "$out\layout"; $test = "$out\test"
Remove-Item $out -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $layout, "$layout\Assets", $test | Out-Null
Copy-Item "$root\src-tauri\target\release\notchy.exe" $layout
Copy-Item "$store\assets\*.png" "$layout\Assets"
(Get-Content "$store\AppxManifest.xml" -Raw).Replace('@VERSION@', $ver) |
  Set-Content "$layout\AppxManifest.xml" -Encoding UTF8 -NoNewline

# 2. resources.pri: lets Windows pick the right logo size (scale-200, targetsize-32...).
Run makepri.exe @('createconfig', '/cf', "$out\priconfig.xml", '/dq', 'en-US', '/pv', '10.0.0', '/o')
# One resources.pri with every size: drop the <packaging> part, which would split sizes into
# resources.scale-200.pri etc. (only used by bundles; a single .msix reads resources.pri only).
$cfg = [xml](Get-Content "$out\priconfig.xml")
$pk = $cfg.SelectSingleNode('/resources/packaging')
if ($pk) { [void]$pk.ParentNode.RemoveChild($pk); $cfg.Save("$out\priconfig.xml") }
Run makepri.exe @('new', '/pr', $layout, '/cf', "$out\priconfig.xml", '/mn', "$layout\AppxManifest.xml", '/of', "$layout\resources.pri", '/o')

Get-ChildItem "$layout\*.pri" | ForEach-Object { Write-Host "PRI: $($_.Name)" }

# 3. The Store package (unsigned). makeappx also checks the manifest against the schema.
$msix = "$out\Pipnotch_${ver}_x64.msix"
Run makeappx.exe @('pack', '/d', $layout, '/p', $msix, '/o')

# 4. Test copy for the owner's PC: self-signed certificate with the SAME Publisher as the
#    manifest (Windows requires that), made fresh here. The private key is deleted at the end;
#    only the public .cer ships, so nobody can sign anything else with it.
$publisher = ([xml](Get-Content "$layout\AppxManifest.xml")).Package.Identity.Publisher
$cert = New-SelfSignedCertificate -Type Custom -Subject $publisher -KeyUsage DigitalSignature `
  -FriendlyName 'Pipnotch test package (not from the Store)' -CertStoreLocation 'Cert:\CurrentUser\My' `
  -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}') -NotAfter (Get-Date).AddYears(1)
$pw = [guid]::NewGuid().ToString()
$pfx = "$env:RUNNER_TEMP\pipnotch-test.pfx"
Export-PfxCertificate -Cert $cert -FilePath $pfx -Password (ConvertTo-SecureString $pw -AsPlainText -Force) | Out-Null
Export-Certificate -Cert $cert -FilePath "$test\pipnotch-test.cer" | Out-Null
$testMsix = "$test\Pipnotch_${ver}_x64_test.msix"
Copy-Item $msix $testMsix
Run signtool.exe @('sign', '/fd', 'SHA256', '/f', $pfx, '/p', $pw, $testMsix)
Remove-Item $pfx -Force
Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -DeleteKey

Copy-Item "$store\test-install\*" $test
Remove-Item $layout -Recurse -Force
Remove-Item "$out\priconfig.xml" -Force
Get-ChildItem $out -Recurse -File | ForEach-Object { Write-Host ("{0,10:N0}  {1}" -f $_.Length, $_.FullName.Substring($out.Length + 1)) }
