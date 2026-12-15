# Signing an Squirrel PDF Windows release

This preview is unsigned. Windows Authenticode identifies the publisher of an executable. PDF signatures inside Squirrel PDF and signed Git tags serve different purposes.

## Local smoke test

Open Developer PowerShell for Visual Studio with Windows SDK SignTool on PATH. Use a disposable Windows test profile. Run the following in a fresh source checkout with the installer in the parent folder.

```powershell
Get-Command signtool.exe
.\scripts\Test-Sign.ps1 -InputFile ..\Squirrel-PDF-0.8.1-Setup-x64.exe
```

This optional script creates a nonexportable test key with a 14-day certificate under CurrentUser/My. It signs a separate TEST-ONLY copy of the installer without a timestamp. It leaves the original and the trust stores unchanged. An untrusted-chain result is expected. Do not distribute that copy. The script prints the thumbprint to identify the test certificate for later removal using certmgr.msc. Do not remove any other certificate.

## Public release

Choose an appropriate public code-signing certificate or managed service. For local SignTool use, the issuer or token provider must expose the private key to Windows and make the code-signing certificate available in the current user's Personal store. Use an approved HTTPS RFC 3161 timestamp endpoint supplied by the issuer. Review the build and test installation before authorizing a signature.

For a fresh build, follow the README through the runtime staging step. If runtime is already staged from this revision, do not overwrite it. Check the expected certificate and supply its public thumbprint.

```powershell
Get-Command signtool.exe,makensis.exe
Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
  Where-Object { $_.HasPrivateKey -and $_.NotAfter -gt (Get-Date) } |
  Format-List Subject,Issuer,Thumbprint,NotAfter
$thumb = Read-Host "Public code-signing certificate thumbprint"
$tsa = Read-Host "Issuer-provided HTTPS RFC 3161 URL"
python installer/publish.py --thumbprint $thumb --timestamp $tsa
if ($LASTEXITCODE -ne 0) { throw 'Signing failed' }
$path = '..\Squirrel-PDF-0.8.1-Setup-x64-signed.exe'
signtool verify /pa /v /tw $path
if ($LASTEXITCODE -ne 0) { throw 'Verify signature and timestamp before distributing' }
Get-AuthenticodeSignature $path | Format-List Status,SignerCertificate,TimeStamperCertificate
Get-FileHash $path -Algorithm SHA256
```

The Python helper copies and signs the app, signs the NSIS uninstaller during creation, then signs the final installer. It requests SHA-256 for both hashes. The /sha1 option identifies the certificate by thumbprint. On a clean Windows machine verify the installed SquirrelPDF.exe and Uninstall.exe as well. If a cloud provider uses a different signing client, use its own integration at those three signing points. Signing the outer EXE alone leaves the embedded binaries unchanged.

Use a separate protected signing environment. Do not add a PFX, private key, token PIN or service credentials to the repository or to pull-request jobs. Recalculate checksums after signing. Update the filename, signing status, test results and checksums in the release notes. Do not reuse the hashes of the unsigned preview.

## References

- [Microsoft SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool)
- [New-SelfSignedCertificate](https://learn.microsoft.com/en-us/powershell/module/pki/new-selfsignedcertificate)
- [SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)
- [Microsoft Artifact Signing](https://learn.microsoft.com/en-us/azure/artifact-signing/)
- [SignPath Foundation for open source](https://signpath.org/)

## Code signing policy

Squirrel-Ware maintains Squirrel PDF. Version 0.8.1 is an unsigned preview. A release must identify its signing status and provide a checksum of the exact distributed installer. Signing approval belongs to the publisher. Review the tagged source, build inputs, tests and installer contents before authorizing a signature. No signing credentials are available to pull requests. Report unexpected or misrepresented releases through the process in SECURITY.md.

For an open-source signing application, start at [SignPath Foundation](https://signpath.org/) and review its [conditions](https://signpath.org/terms). A Foundation certificate identifies the Foundation as publisher. An independently validated certificate or managed service uses the verified identity approved by its issuer. Confirm the displayed name and geographical eligibility before buying. The GitHub organization name is a project identity and does not establish a certificate subject.
