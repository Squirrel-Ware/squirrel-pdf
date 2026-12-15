# Run only on a fresh Windows test account. Exercises the installed Studio and registry.
param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = 'Stop'
$base = Join-Path $env:LOCALAPPDATA 'Programs\Squirrel PDF'
if (Test-Path $base) { throw "Use a clean test account. Found $base." }
$p = Start-Process -FilePath (Resolve-Path $Installer).Path -ArgumentList '/S' -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "Setup exited with $($p.ExitCode)" }
try {
    & "$base\Studio\python.exe" -I -B -X utf8 "$PSScriptRoot\..\tests\installed_windows.py"
    if ($LASTEXITCODE -ne 0) { throw 'Installed application checks failed' }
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
    throw 'Install directory or PDF registration still exists'
}
