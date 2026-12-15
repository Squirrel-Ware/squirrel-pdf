# Run only on a fresh Windows test account. Exercises the installed Studio and registry.
param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = 'Stop'
$base = Join-Path $env:LOCALAPPDATA 'Programs\Squirrel PDF'
if (Test-Path $base) { throw "Use a clean test account. Found $base." }
$p = Start-Process -FilePath (Resolve-Path $Installer).Path -ArgumentList '/S' -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "Setup exited with $($p.ExitCode)" }
try {
    $python = Join-Path $base "Studio\python.exe"
    $version = & $python --version
    if ($LASTEXITCODE -ne 0 -or $version -ne "Python 3.13.17") {
        throw "Unexpected embedded Python version: $version"
    }
    Write-Host "Embedded Python: $version"

    $qpdf = & $python -I -B -X utf8 -c "import pikepdf; print(pikepdf.__libqpdf_version__)"
    if ($LASTEXITCODE -ne 0 -or $qpdf -ne "12.4.3") {
        throw "Unexpected QPDF version: $qpdf"
    }
    Write-Host "QPDF version: $qpdf"
    $legacy = @(Get-ChildItem "$base\Studio" -Recurse -File |
        Where-Object { $_.Name -match "python312|cp312" })
    if ($legacy.Count -gt 0) {
        $legacy | Select-Object -ExpandProperty FullName
        throw "Legacy Python 3.12 files detected"
    }
    foreach ($name in @("python313.dll", "python313.zip", "python313._pth")) {
        if (!(Test-Path -LiteralPath (Join-Path "$base\Studio" $name) -PathType Leaf)) {
            throw "Required runtime file missing: $name"
        }
    }
    Write-Host "Runtime version and legacy checks passed"
    & "$base\Studio\python.exe" -I -B -X utf8 "$PSScriptRoot\..\tests\installed_windows.py"
    if ($LASTEXITCODE -ne 0) { throw 'Installed application checks failed' }
    Write-Host "Testing simulated legacy runtime cleanup"
    $obsoleteFiles = @(
        'packages\pikepdf.libs\msvcp140-7c26614e1d733892c2deac7e245ce115.dll'
        'packages\pikepdf.libs\qpdf30-14efc7eef6c9cae2095b94960308fa11.dll'
        '_msi.pyd'
        'packages\PIL\_avif.cp312-win_amd64.pyd'
        'packages\PIL\_imaging.cp312-win_amd64.pyd'
        'packages\PIL\_imagingcms.cp312-win_amd64.pyd'
        'packages\PIL\_imagingft.cp312-win_amd64.pyd'
        'packages\PIL\_imagingmath.cp312-win_amd64.pyd'
        'packages\PIL\_imagingmorph.cp312-win_amd64.pyd'
        'packages\PIL\_imagingtk.cp312-win_amd64.pyd'
        'packages\PIL\_webp.cp312-win_amd64.pyd'
        'packages\_cffi_backend.cp312-win_amd64.pyd'
        'packages\bidi\bidi.cp312-win_amd64.pyd'
        'packages\charset_normalizer\cd.cp312-win_amd64.pyd'
        'packages\charset_normalizer\md.cp312-win_amd64.pyd'
        'packages\lxml\_elementpath.cp312-win_amd64.pyd'
        'packages\lxml\builder.cp312-win_amd64.pyd'
        'packages\lxml\etree.cp312-win_amd64.pyd'
        'packages\lxml\html\_difflib.cp312-win_amd64.pyd'
        'packages\lxml\html\diff.cp312-win_amd64.pyd'
        'packages\lxml\objectify.cp312-win_amd64.pyd'
        'packages\lxml\sax.cp312-win_amd64.pyd'
        'packages\pikepdf\_core.cp312-win_amd64.pyd'
        'packages\yaml\_yaml.cp312-win_amd64.pyd'
        'python312._pth'
        'python312.dll'
        'python312.zip'
    )
    foreach ($relative in $obsoleteFiles) {
        $file = Join-Path "$base\Studio" $relative
        if (Test-Path -LiteralPath $file) {
            throw "Unexpected existing legacy file: $relative"
        }
        New-Item -ItemType Directory -Force -Path (Split-Path $file) | Out-Null
        Set-Content -LiteralPath $file -Value "Legacy upgrade test"
    }
    $p = Start-Process -FilePath (Resolve-Path $Installer).Path -ArgumentList '/S' -Wait -PassThru
    if ($p.ExitCode -ne 0) {
        throw "Upgrade exited with $($p.ExitCode)"
    }
    foreach ($relative in $obsoleteFiles) {
        if (Test-Path -LiteralPath (Join-Path "$base\Studio" $relative)) {
            throw "Upgrade left obsolete file: $relative"
        }
    }
    $version = & $python --version
    if ($LASTEXITCODE -ne 0 -or $version -ne "Python 3.13.17") {
        throw "Runtime version mismatch after upgrade"
    }
    & $python -I -B -X utf8 "$PSScriptRoot\..\tests\installed_windows.py"
    if ($LASTEXITCODE -ne 0) {
        throw "Installed application checks failed after upgrade"
    }

    $qpdf = & $python -I -B -X utf8 -c "import pikepdf; print(pikepdf.__libqpdf_version__)"
    if ($LASTEXITCODE -ne 0 -or $qpdf -ne "12.4.3") {
        throw "Unexpected QPDF version: $qpdf"
    }
    Write-Host "QPDF version: $qpdf"
    Write-Host "Simulated legacy runtime cleanup PASSED"
    $reader = (Get-Item "$base\SquirrelPDF.exe").VersionInfo
    if ($reader.CompanyName -ne 'Squirrel-Ware' -or $reader.ProductName -ne 'Squirrel PDF') {
        throw 'Reader publisher or product metadata mismatch'
    }
} finally {
    $uninstaller = Join-Path $base 'Uninstall.exe'
    if (Test-Path $uninstaller) {
        $p = Start-Process $uninstaller -ArgumentList '/S' -Wait -PassThru
        if ($p.ExitCode -ne 0) { throw "Uninstall exited with $($p.ExitCode)" }
    }
}
$deadline = (Get-Date).AddSeconds(60)
while ((Test-Path $base) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 1 }
if ((Test-Path $base) -or (Test-Path 'HKCU:\Software\Classes\SquirrelPDF.Document')) {

    Write-Host "===== UNINSTALL DIAGNOSTICS ====="

    if (Test-Path -LiteralPath $base) {
        Write-Host "Remaining installation files:"
        Get-ChildItem -LiteralPath $base -Recurse -Force |
            Select-Object FullName, Length |
            Format-List
    }

    $progId = 'HKCU:\Software\Classes\SquirrelPDF.Document'

    if (Test-Path -LiteralPath $progId) {
        Write-Host "Remaining PDF registration:"
        Get-Item -LiteralPath $progId
        Get-ChildItem -LiteralPath $progId -Recurse
    }

    throw 'Install directory or PDF registration still exists'
}


Write-Host "Testing component choice preservation"

$arp = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\SquirrelPDF"
$desktop = [Environment]::GetFolderPath("DesktopDirectory")
$shortcut = Join-Path $desktop "Squirrel PDF.lnk"
$installerPath = (Resolve-Path $Installer).Path

if ((Test-Path $base) -or (Test-Path $arp) -or (Test-Path $shortcut)) {
    throw "Expected a clean installation state"
}

try {
    New-Item -Path $arp -Force | Out-Null

    New-ItemProperty -Path $arp -Name "InstallLocation" `
        -Value $base -PropertyType String -Force | Out-Null

    New-ItemProperty -Path $arp -Name "Studio" `
        -Value 0 -PropertyType DWord -Force | Out-Null

    New-ItemProperty -Path $arp -Name "DesktopShortcut" `
        -Value 0 -PropertyType DWord -Force | Out-Null

    Write-Host "Simulating previous core-only component choices"

    for ($i = 1; $i -le 2; $i++) {
        $p = Start-Process -FilePath $installerPath `
            -ArgumentList "/S" -Wait -PassThru

        if ($p.ExitCode -ne 0) {
            throw "Core-only installation exited with $($p.ExitCode)"
        }

        if (!(Test-Path "$base\SquirrelPDF.exe" -PathType Leaf)) {
            throw "Reader executable missing"
        }

        if (Test-Path "$base\Studio") {
            throw "Studio installed despite previous disabled choice"
        }

        if (Test-Path $shortcut) {
            throw "Desktop shortcut unexpectedly created"
        }

        $entry = Get-ItemProperty -LiteralPath $arp

        if ($entry.Studio -ne 0 -or $entry.DesktopShortcut -ne 0) {
            throw "Component registry values were not preserved"
        }

        Write-Host "Core-only component preservation pass $i PASSED"
    }

    Write-Host "Component choice preservation PASSED"

} finally {
    $uninstaller = Join-Path $base "Uninstall.exe"

    if (Test-Path -LiteralPath $uninstaller) {
        $p = Start-Process -FilePath $uninstaller `
            -ArgumentList "/S" -Wait -PassThru

        if ($p.ExitCode -ne 0) {
            throw "Core-only uninstall failed: $($p.ExitCode)"
        }
    } elseif (!(Test-Path $base)) {
        Remove-Item -LiteralPath $arp -ErrorAction SilentlyContinue
    }
}

$deadline = (Get-Date).AddSeconds(60)

while ((Test-Path $base) -and (Get-Date) -lt $deadline) {
    Start-Sleep -Seconds 1
}

foreach ($item in @(
    $base,
    $arp,
    $shortcut,
    "HKCU:\Software\Classes\SquirrelPDF.Document",
    "HKCU:\Software\SquirrelPDF\Capabilities"
)) {
    if (Test-Path -LiteralPath $item) {
        throw "Core-only uninstall left: $item"
    }
}

Write-Host "Core-only uninstall PASSED"
Write-Host "ALL INSTALLER TESTS PASSED"
