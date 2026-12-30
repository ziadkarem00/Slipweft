$ErrorActionPreference='Stop'
$dir = 'portable'
New-Item -ItemType Directory -Path $dir | Out-Null
Copy-Item target/release/slipweft.exe,LICENSE,packaging/START-HERE.txt -Destination $dir
Copy-Item examples/routing/multilingual.csv "$dir/multilingual.csv"
Copy-Item examples/inbox/01.csv "$dir/sample.csv"
$zip = 'Slipweft-v1.1.0-windows-x64.zip'
Compress-Archive -Path "$dir/*" -DestinationPath $zip
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  $zip" | Set-Content SHA256SUMS.txt -Encoding ascii
Expand-Archive $zip -DestinationPath 'extracted'
python tests/desktop.py extracted/slipweft.exe
if ($LASTEXITCODE) { throw 'Portable smoke test failed' }

