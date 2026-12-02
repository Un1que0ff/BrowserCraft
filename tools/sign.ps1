# Signs Windows files (BrowserCraft.exe, BrowserCraftSetup.exe) so Windows
# SmartScreen trusts them. Used by .github/workflows/release.yml; does nothing
# (and says so) when no signing is set up. See docs/SIGNING.md.
#
#   pwsh tools/sign.ps1 <file> [<file> ...]
#
# Ways to sign, chosen by which settings exist (GitHub secrets -> environment):
#  * Azure Trusted Signing:  AZURE_TENANT_ID, AZURE_CLIENT_ID, AZURE_CLIENT_SECRET,
#                            TRUSTED_SIGNING_ENDPOINT, TRUSTED_SIGNING_ACCOUNT,
#                            TRUSTED_SIGNING_PROFILE
#  * A certificate file:     SIGN_PFX_BASE64 (the .pfx, base64), SIGN_PFX_PASSWORD
param([Parameter(ValueFromRemainingArguments = $true)][string[]]$Files)
$ErrorActionPreference = "Stop"
$Files = $Files | ForEach-Object { (Resolve-Path $_).Path }
$timestamp = "http://timestamp.acs.microsoft.com"

if ($env:TRUSTED_SIGNING_ACCOUNT -and $env:AZURE_CLIENT_ID) {
    Write-Host "Signing with Azure Trusted Signing ($env:TRUSTED_SIGNING_ACCOUNT / $env:TRUSTED_SIGNING_PROFILE)"
    if (-not (Get-Module -ListAvailable -Name TrustedSigning)) {
        Install-Module -Name TrustedSigning -Scope CurrentUser -Force -AllowClobber
    }
    # The Azure login comes from AZURE_TENANT_ID / AZURE_CLIENT_ID / AZURE_CLIENT_SECRET.
    Invoke-TrustedSigning -Endpoint $env:TRUSTED_SIGNING_ENDPOINT `
        -CodeSigningAccountName $env:TRUSTED_SIGNING_ACCOUNT `
        -CertificateProfileName $env:TRUSTED_SIGNING_PROFILE `
        -Files ($Files -join ",") -FileDigest SHA256 `
        -TimestampRfc3161 $timestamp -TimestampDigest SHA256
}
elseif ($env:SIGN_PFX_BASE64) {
    Write-Host "Signing with the certificate file from SIGN_PFX_BASE64"
    $pfx = Join-Path ([IO.Path]::GetTempPath()) "browsercraft-sign.pfx"
    [IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:SIGN_PFX_BASE64))
    try {
        $signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin" -Recurse -Filter signtool.exe |
            Where-Object { $_.FullName -match "\\x64\\" } | Sort-Object FullName -Descending | Select-Object -First 1
        if (-not $signtool) { throw "signtool.exe not found (Windows SDK)" }
        foreach ($f in $Files) {
            & $signtool.FullName sign /fd SHA256 /f $pfx /p $env:SIGN_PFX_PASSWORD /tr $timestamp /td SHA256 $f
            if ($LASTEXITCODE) { throw "signtool failed for $f" }
        }
    }
    finally { Remove-Item $pfx -Force -ErrorAction SilentlyContinue }
}
else {
    Write-Host "No code signing set up (see docs/SIGNING.md): the files stay unsigned."
    exit 0
}

# Every file must now carry a valid signature.
foreach ($f in $Files) {
    $s = Get-AuthenticodeSignature $f
    Write-Host "$([IO.Path]::GetFileName($f)): $($s.Status) - $($s.SignerCertificate.Subject)"
    if ($s.Status -ne "Valid") { throw "$f is not validly signed" }
}
