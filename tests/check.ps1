param([Parameter(Mandatory)][string]$Sdk)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path $Sdk).Path
$d = "$root/runtime/deps"
$env:PATH = "$d;$root/runtime/bin;$env:PATH"
$testExe = Join-Path $env:TEMP ("kotost-render-" + [guid]::NewGuid() + ".exe")
try {
    rustc --edition 2024 -C prefer-dynamic --test --crate-name kotost_firstperson -L "dependency=$root/api/deps" -L "dependency=$root/api/host" -L "dependency=$d" --extern "horizon_mod_api=$d/mod_api.dll" --extern "mod_api=$d/mod_api.dll" --extern "mod_vocab=$d/mod_vocab.dll" -o $testExe "$PSScriptRoot/render.rs"
    if ($LASTEXITCODE) { throw 'Test compilation failed' }
    & $testExe --test-threads=1
    if ($LASTEXITCODE) { throw 'Render tests failed' }
} finally {
    if (Test-Path -LiteralPath $testExe) { Remove-Item -LiteralPath $testExe }
}
