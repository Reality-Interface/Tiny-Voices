<#
.SYNOPSIS
    Authenticode-signs Tiny Voices locally compiled binaries using a Code Signing certificate
    installed in CurrentUser\My or LocalMachine\My (for Windows Defender ASR compliance).
#>
param(
    [string]$Thumbprint = "",
    [string]$TargetDir = "target"
)

$ErrorActionPreference = "Stop"

$cert = $null
if (-not [string]::IsNullOrWhiteSpace($Thumbprint)) {
    $cert = Get-ChildItem Cert:\CurrentUser\My, Cert:\LocalMachine\My -CodeSigningCert -ErrorAction SilentlyContinue |
        Where-Object { $_.Thumbprint -eq $Thumbprint } | Select-Object -First 1
} else {
    $cert = Get-ChildItem Cert:\CurrentUser\My, Cert:\LocalMachine\My -CodeSigningCert -ErrorAction SilentlyContinue |
        Sort-Object NotAfter -Descending | Select-Object -First 1
}

if (-not $cert) {
    Write-Error "No Authenticode Code Signing certificate found in Cert:\CurrentUser\My or Cert:\LocalMachine\My."
    exit 1
}

Write-Host "Using certificate: $($cert.Subject) ($($cert.Thumbprint))" -ForegroundColor Cyan
$files = Get-ChildItem -Path $TargetDir -Recurse -Include *.exe,*.dll -ErrorAction SilentlyContinue
if (-not $files) {
    Write-Host "No .exe or .dll artifacts found under '$TargetDir'."
    exit 0
}

foreach ($f in $files) {
    $res = Set-AuthenticodeSignature -FilePath $f.FullName -Certificate $cert -HashAlgorithm SHA256
    Write-Host ("{0}: {1}" -f $f.Name, $res.Status)
}
