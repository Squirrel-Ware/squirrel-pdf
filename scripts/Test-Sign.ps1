# Run manually on a disposable Windows test profile with the Windows SDK installed.
# Never add this test certificate to Trusted Root. Never publish this output.
[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$InputFile)
$ErrorActionPreference = 'Stop'
$tool = (Get-Command signtool.exe -ErrorAction Stop).Source
$item = Get-Item -LiteralPath $InputFile
if ($item.PSIsContainer -or $item.Extension -ne '.exe') { throw 'Choose an unsigned EXE file.' }
if ((Get-AuthenticodeSignature -LiteralPath $item.FullName).Status -ne 'NotSigned') { throw 'Expected an unsigned file.' }
$copy = Join-Path $item.DirectoryName ($item.BaseName + '-TEST-ONLY.exe')
if (Test-Path -LiteralPath $copy) { throw 'The test file already exists.' }
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=Squirrel PDF Local Test Only' -CertStoreLocation 'Cert:\CurrentUser\My' -KeyExportPolicy NonExportable -NotAfter (Get-Date).AddDays(14)
Write-Output ("Test certificate in CurrentUser\My, thumbprint " + $cert.Thumbprint)
[System.IO.File]::Copy($item.FullName, $copy, $false)
& $tool sign /s My /sha1 $cert.Thumbprint /fd SHA256 $copy
if ($LASTEXITCODE -ne 0) { throw 'Test signing failed.' }
$signature = Get-AuthenticodeSignature -LiteralPath $copy
if ($signature.SignerCertificate.Thumbprint -ne $cert.Thumbprint) { throw 'Unexpected signer.' }
$signature | Format-List Path, Status, StatusMessage, SignerCertificate
Write-Output 'Test only. An untrusted-chain status is expected. The original file is unchanged.'
