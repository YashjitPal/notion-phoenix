$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$stage = Join-Path $root ("target/phoenix-package-" + [guid]::NewGuid().ToString('N'))
$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Path $dist -Force | Out-Null
New-Item -ItemType Directory -Path "$stage/assets" | Out-Null
$exe = Join-Path $root 'target/release/nori.exe'
if ((Get-Item -LiteralPath $exe).VersionInfo.ProductName -ne 'Notion Phoenix') {
    throw 'Build the branded release executable before packaging.'
}
Copy-Item -LiteralPath $exe -Destination "$stage/Notion Phoenix.exe"
Copy-Item -Path "$root/README.md", "$root/GUIDE.md", "$root/SYNC.md", "$root/LICENSE", "$root/LICENSE-*", "$root/NOTICE-*" -Destination $stage
Copy-Item -Path "$root/assets/tour.webp", "$root/assets/sync-demo.webp", "$root/assets/phoenix.png", "$root/assets/editor.png", "$root/assets/showcase.png", "$root/assets/sync.png" -Destination "$stage/assets"
Copy-Item -Path "$root/assets/phoenix-96.png", "$root/assets/links-cards.png", "$root/assets/two-tabs.webp", "$root/assets/two-tabs.csv" -Destination "$stage/assets"
$archive = Join-Path $dist 'Notion-Phoenix-Windows-x64.zip'
Compress-Archive -Path "$stage/*" -DestinationPath $archive -Force
$hash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  Notion-Phoenix-Windows-x64.zip" | Set-Content -LiteralPath "$dist/SHA256SUMS" -Encoding ascii
Write-Output $archive
Write-Output $hash
