# Helper script to launch OpenHeadphone (Tauri v2) on Windows with Cargo + VS Build Tools loaded.
$ErrorActionPreference = "Stop"

# Ensure Cargo is on PATH
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $cargoBin) -and ($env:PATH -notlike "*$cargoBin*")) {
    $env:PATH = "$cargoBin;$env:PATH"
}

# Locate vcvars64.bat (Visual Studio 18 / 2022 / 2019 Build Tools)
$vcvarsCandidates = @(
    "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat",
    "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat",
    "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
)
$vcvars = $vcvarsCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1

if ($vcvars) {
    Write-Host "Loading Visual Studio C++ environment from $vcvars ..." -ForegroundColor Cyan
    cmd /c "`"$vcvars`" >nul && pnpm tauri dev"
} else {
    pnpm tauri dev
}
