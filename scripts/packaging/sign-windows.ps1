# Sign one file with the code-signing certificate that SimplySign Desktop provides.
#
#   powershell -File sign-windows.ps1 -Path <file> [-Description RoamKey]
#
# Run it in the desktop session where SimplySign Desktop is signed in; from a
# service or SSH session the private key is unreachable and signtool hangs.
# RELEASE_WIN_SIGN_CERT_SHA1 picks the certificate if there is more than one, and
# RELEASE_WIN_TIMESTAMP_URL overrides the timestamp server.
param([Parameter(Mandatory)][string]$Path, [string]$Description = 'RoamKey')
$ErrorActionPreference = 'Stop'

$certs = @(Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
    Where-Object { $_.HasPrivateKey -and $_.NotAfter -gt (Get-Date) })
if ($env:RELEASE_WIN_SIGN_CERT_SHA1) {
    $certs = @($certs | Where-Object { $_.Thumbprint -eq $env:RELEASE_WIN_SIGN_CERT_SHA1 })
}
if ($certs.Count -ne 1) { throw "expected 1 usable code-signing certificate, found $($certs.Count)" }
$timestamp = if ($env:RELEASE_WIN_TIMESTAMP_URL) { $env:RELEASE_WIN_TIMESTAMP_URL } else { 'http://time.certum.pl' }
$signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $signtool) { throw 'signtool.exe not found; install the Windows SDK' }

function Invoke-SignTool([string]$Arguments) {
    # With SimplySign signed out, signtool waits forever for the private key.
    $info = New-Object Diagnostics.ProcessStartInfo $signtool.FullName, $Arguments
    $info.UseShellExecute = $false
    $p = [Diagnostics.Process]::Start($info)
    if (-not $p.WaitForExit(120000)) { $p.Kill(); throw 'signtool timed out; is SimplySign Desktop signed in?' }
    if ($p.ExitCode) { throw "signtool failed: $($p.ExitCode)" }
}

# Same lock file and format as Xanto's packaging, so two builds on one machine
# never use the certificate at the same time.
$lock = if ($env:XANTO_WINDOWS_SIGN_LOCK_PATH) { $env:XANTO_WINDOWS_SIGN_LOCK_PATH } else { Join-Path $env:TEMP 'xanto-windows-sign.lock' }
$content = @{ pid = $PID; token = [guid]::NewGuid().ToString(); acquiredAt = (Get-Date).ToUniversalTime().ToString('o') } | ConvertTo-Json -Compress
$deadline = (Get-Date).AddMinutes(30)
while ($true) {
    try {
        $f = [IO.File]::Open($lock, 'CreateNew', 'Write')
        $bytes = [Text.Encoding]::UTF8.GetBytes($content)
        $f.Write($bytes, 0, $bytes.Length); $f.Close()
        break
    } catch [IO.IOException] {
        $seen = Get-Content $lock -Raw -ErrorAction SilentlyContinue
        $owner = try { ($seen | ConvertFrom-Json).pid } catch { $null }
        if ($owner -and -not (Get-Process -Id $owner -ErrorAction SilentlyContinue)) {
            # Its build was killed. Re-read, so a lock taken meanwhile is left alone.
            if ((Get-Content $lock -Raw -ErrorAction SilentlyContinue) -eq $seen) { Remove-Item $lock -ErrorAction SilentlyContinue }
        } elseif ((Get-Date) -gt $deadline) { throw "another build has held the signing lock for 30 minutes: $lock" }
        Start-Sleep 1
    }
}
try {
    # The timestamp server fails now and then; a repeated attempt usually works.
    for ($try = 1; ; $try++) {
        try {
            Invoke-SignTool "sign /sha1 $($certs[0].Thumbprint) /fd sha256 /tr $timestamp /td sha256 /d `"$Description`" `"$Path`""
            break
        } catch {
            if ($try -ge 6 -or "$_" -match 'timed out') { throw }
            Start-Sleep 10
        }
    }
} finally {
    if ((Get-Content $lock -Raw -ErrorAction SilentlyContinue) -eq $content) { Remove-Item $lock }
}
Invoke-SignTool "verify /pa `"$Path`""
$sig = Get-AuthenticodeSignature $Path
if ($sig.Status -ne 'Valid' -or -not $sig.TimeStamperCertificate) { throw "signature is $($sig.Status), or has no timestamp" }
