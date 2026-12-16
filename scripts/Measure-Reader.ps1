# Use a clean Windows test profile. Times refer to window creation, not first page paint.
param(
  [Parameter(Mandatory)][string]$Application,
  [Parameter(Mandatory)][string]$Document,
  [ValidateRange(1,20)][int]$Runs=3,
  [string]$Output='reader-measurements.csv'
)
$ErrorActionPreference='Stop'
$exe=(Resolve-Path -LiteralPath $Application).Path
$pdf=(Resolve-Path -LiteralPath $Document).Path
if (Test-Path -LiteralPath $Output) { throw 'Choose a new output filename.' }
if (Get-Process -Name ([IO.Path]::GetFileNameWithoutExtension($exe)) -ErrorAction SilentlyContinue) { throw 'Close the running copy before measurement.' }
foreach ($mode in @('Reader','Editor')) {
  for ($run=1; $run -le $Runs; $run++) {
    $flag=if($mode -eq 'Editor'){'--editor'}else{'--new-window'}
    $watch=[Diagnostics.Stopwatch]::StartNew()
    $p=Start-Process -FilePath $exe -ArgumentList "$flag ""$pdf""" -PassThru
    while (!$p.HasExited -and !$p.MainWindowHandle -and $watch.Elapsed.TotalSeconds -lt 30) {
      Start-Sleep -Milliseconds 30
      $p.Refresh()
    }
    if ($p.HasExited -or !$p.MainWindowHandle) {throw 'No test window appeared.'}
    $startup=$watch.ElapsedMilliseconds
    Start-Sleep -Seconds 6
    $all=Get-CimInstance Win32_Process
    $ids=@($p.Id)
    do {
      $more=@($all | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids } | Select-Object -ExpandProperty ProcessId)
      $ids+=$more
    } while ($more.Count)
    $live=Get-Process -Id $ids -ErrorAction SilentlyContinue
    $private=($live | Measure-Object PrivateMemorySize64 -Sum).Sum
    [pscustomobject]@{
      Mode=$mode
      Run=$run
      WindowMs=$startup
      Processes=@($live).Count
      PrivateMiB=[math]::Round($private/1MB,1)
      Build=[Environment]::OSVersion.Version.ToString()
      PdfBytes=(Get-Item -LiteralPath $pdf).Length
    } | Export-Csv -LiteralPath $Output -NoTypeInformation -Append
    [void]$p.CloseMainWindow()
    if (!$p.WaitForExit(15000)) {throw 'Close the test window manually before repeating.'}
  }
}
Import-Csv -LiteralPath $Output | Format-Table
