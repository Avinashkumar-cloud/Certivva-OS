$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$targets = Get-ChildItem -Path (Join-Path $root "kernel\src"), (Join-Path $root "docs\branding") -Recurse -File -Include *.rs,*.md

$bad = @()
foreach ($f in $targets) {
    $content = Get-Content $f.FullName -Raw
    if ($content -match "\bNOVA OS\b" -or $content -match "\bCERTIVA\b" -or $content -match "\bCERTIVAA\b" -or $content -match "\bCERTIVVA OS\b") {
        $bad += $f.FullName
    }
}

if ($bad.Count -gt 0) {
    Write-Error "Branding check failed in: $($bad -join ', ')"
    exit 1
}
Write-Output "CERTIVVAA OS branding check passed."
