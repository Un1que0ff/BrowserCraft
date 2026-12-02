# Code signing BrowserCraft on Windows

Unsigned programs make Windows SmartScreen show *"Windows protected your PC"*
until enough people have downloaded them. Signed releases don't. The release
workflow (`.github/workflows/release.yml`) signs `BrowserCraft.exe` and
`BrowserCraftSetup.exe` by itself as soon as one of the options below is set
up; until then releases stay unsigned, as before. `tools/sign.ps1` does the
signing and checks every signature afterwards.

Since June 2023 a code-signing key must be kept in secure hardware (a token or
a cloud service), so a certificate file you could simply upload no longer
exists for new certificates. These are the options:

## 1. SignPath Foundation - free for open-source projects (recommended to start)

[SignPath Foundation](https://signpath.org/) signs open-source projects for
free with its own certificate (the publisher shown is "SignPath Foundation",
naming your project).

1. Apply at <https://signpath.org/apply> with the repository
   <https://github.com/Un1que0ff/BrowserCraft>. They check that the project is
   open source (MIT license here) and that releases are built by GitHub Actions
   from the public code (they are).
2. Once accepted, SignPath gives you an organization id, a project, a signing
   policy and an API token, and the step to add to the workflow (their GitHub
   action `signpath/github-action-submit-signing-request`, which sends the
   built files and gets them back signed). Add that step after "Build
   BrowserCraft.exe" and after "Build BrowserCraftSetup.exe", in place of the
   two "Sign" steps.

## 2. Azure Trusted Signing - about 10 USD a month (built in)

Microsoft's signing service; the signature shows your own name.

1. In the Azure portal create a **Trusted Signing account** and complete
   **identity validation** (as an individual or a company), then a
   **certificate profile** (Public Trust).
2. Create an app registration (service principal) and give it the role
   **Trusted Signing Certificate Profile Signer** on the account.
3. In the GitHub repository: Settings -> Secrets and variables -> Actions ->
   New repository secret, add:

   | Secret | Value |
   |---|---|
   | `AZURE_TENANT_ID` | the directory (tenant) id |
   | `AZURE_CLIENT_ID` | the app registration's client id |
   | `AZURE_CLIENT_SECRET` | a client secret of it |
   | `TRUSTED_SIGNING_ENDPOINT` | the account's endpoint, e.g. `https://weu.codesigning.azure.net/` |
   | `TRUSTED_SIGNING_ACCOUNT` | the account name |
   | `TRUSTED_SIGNING_PROFILE` | the certificate profile name |

The next release run signs both files (with Microsoft's `TrustedSigning`
PowerShell module).

## 3. A certificate file you already have (.pfx)

Only for older certificates that can still be exported. Add the secrets
`SIGN_PFX_BASE64` (the file, base64: `[Convert]::ToBase64String([IO.File]::ReadAllBytes("cert.pfx"))`)
and `SIGN_PFX_PASSWORD`.

## Signing your own builds

`build.bat` signs local builds too; see "Code signing (optional)" in the README
(`BROWSERCRAFT_SIGN_THUMBPRINT`, `BROWSERCRAFT_SIGN_PFX`, `BROWSERCRAFT_SIGN_ARGS`).

## Checking a signed file

```powershell
Get-AuthenticodeSignature .\BrowserCraftSetup.exe | Format-List Status, SignerCertificate
```
