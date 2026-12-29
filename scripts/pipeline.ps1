<#
.SYNOPSIS
    Script de Compilación, Pruebas y Despliegue para AdventureWorks Live Pulse (PowerShell).
.DESCRIPTION
    Compila, prueba y despliega los proyectos data-generator (Python), stream-core (Rust)
    y live-dashboard (Angular) de forma conjunta o individual.
.EXAMPLE
    .\scripts\pipeline.ps1 -Action all
.EXAMPLE
    .\scripts\pipeline.ps1 -Action test -Target stream-core
.EXAMPLE
    .\scripts\pipeline.ps1 -Action deploy -Target all
#>

[CmdletBinding()]
param(
    [ValidateSet("build", "test", "deploy", "stop", "all")]
    [string]$Action = "all",

    [ValidateSet("all", "data-generator", "stream-core", "live-dashboard")]
    [string]$Target = "all"
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $PSScriptRoot

function Write-Log {
    param([string]$Message)
    Write-Host ""
    Write-Host "[AW-PULSE] $Message" -ForegroundColor Cyan
}

function Assert-Command {
    param([string]$Name)
    if (-not (Get-Command $Name -ErrorAction SilentlyContinue)) {
        throw "Comando requerido no encontrado en PATH: $Name"
    }
}

function Invoke-Checked {
    param(
        [string]$FilePath,
        [string[]]$Arguments
    )
    & $FilePath @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "El comando '$FilePath $($Arguments -join ' ')' falló con código de salida $LASTEXITCODE."
    }
}

# ------------------------------------------------------------------------------
# BUILD
# ------------------------------------------------------------------------------
function Build-DataGenerator {
    Write-Log "Compilando / preparando data-generator (Python)..."
    Assert-Command "python"
    Push-Location (Join-Path $RootDir "data-generator")
    try {
        if (-not (Test-Path ".venv")) {
            Invoke-Checked "python" @("-m", "venv", ".venv")
        }
        $venvPython = Join-Path ".venv" "Scripts\python.exe"
        Invoke-Checked $venvPython @("-m", "pip", "install", "--upgrade", "pip")
        Invoke-Checked $venvPython @("-m", "pip", "install", "-e", ".[dev]")

        $pyFiles = Get-ChildItem -Path "src", "tests" -Filter "*.py" | ForEach-Object { $_.FullName }
        Invoke-Checked $venvPython (@("-m", "py_compile") + $pyFiles)
    }
    finally {
        Pop-Location
    }
}

function Build-StreamCore {
    Write-Log "Compilando stream-core (Rust --release)..."
    Assert-Command "cargo"
    Push-Location (Join-Path $RootDir "stream-core")
    try {
        Invoke-Checked "cargo" @("build", "--release")
    }
    finally {
        Pop-Location
    }
}

function Build-LiveDashboard {
    Write-Log "Compilando live-dashboard (Angular)..."
    Assert-Command "npm"
    Push-Location (Join-Path $RootDir "live-dashboard")
    try {
        Invoke-Checked "npm" @("install")
        Invoke-Checked "npm" @("run", "build")
    }
    finally {
        Pop-Location
    }
}

function Invoke-Build {
    switch ($Target) {
        "all" {
            Build-DataGenerator
            Build-StreamCore
            Build-LiveDashboard
        }
        "data-generator" { Build-DataGenerator }
        "stream-core"    { Build-StreamCore }
        "live-dashboard" { Build-LiveDashboard }
    }
}

# ------------------------------------------------------------------------------
# TEST
# ------------------------------------------------------------------------------
function Test-DataGenerator {
    Write-Log "Ejecutando pruebas y lint en data-generator (Python)..."
    Push-Location (Join-Path $RootDir "data-generator")
    try {
        $venvRuff = Join-Path ".venv" "Scripts\ruff.exe"
        $venvPytest = Join-Path ".venv" "Scripts\pytest.exe"
        if (-not (Test-Path $venvPytest)) {
            Build-DataGenerator
        }
        Invoke-Checked $venvRuff @("check", "src", "tests")
        Invoke-Checked $venvPytest @("-v")
    }
    finally {
        Pop-Location
    }
}

function Test-StreamCore {
    Write-Log "Ejecutando pruebas, formato y Clippy en stream-core (Rust)..."
    Assert-Command "cargo"
    Push-Location (Join-Path $RootDir "stream-core")
    try {
        Invoke-Checked "cargo" @("fmt", "--all", "--", "--check")
        Invoke-Checked "cargo" @("clippy", "--all-targets", "--", "-D", "warnings")
        Invoke-Checked "cargo" @("test", "--verbose")
    }
    finally {
        Pop-Location
    }
}

function Test-LiveDashboard {
    Write-Log "Ejecutando verificación de tipos y build en live-dashboard (Angular)..."
    Assert-Command "npm"
    Push-Location (Join-Path $RootDir "live-dashboard")
    try {
        if (-not (Test-Path "node_modules")) {
            Invoke-Checked "npm" @("install")
        }
        Invoke-Checked "npx" @("tsc", "--noEmit")
        Invoke-Checked "npm" @("run", "build")
    }
    finally {
        Pop-Location
    }
}

function Invoke-Tests {
    switch ($Target) {
        "all" {
            Test-DataGenerator
            Test-StreamCore
            Test-LiveDashboard
        }
        "data-generator" { Test-DataGenerator }
        "stream-core"    { Test-StreamCore }
        "live-dashboard" { Test-LiveDashboard }
    }
}

# ------------------------------------------------------------------------------
# DEPLOY / STOP
# ------------------------------------------------------------------------------
function Invoke-Deploy {
    Write-Log "Desplegando stack con Docker Compose (Target=$Target)..."
    Assert-Command "docker"
    Push-Location $RootDir
    try {
        if ($Target -eq "all") {
            Invoke-Checked "docker" @("compose", "up", "-d", "--build")
        }
        else {
            Invoke-Checked "docker" @("compose", "up", "-d", "--build", $Target)
        }

        Invoke-Checked "docker" @("compose", "ps")

        if ($Target -eq "all" -or $Target -eq "stream-core") {
            Write-Log "Verificando salud de stream-core (http://localhost:3000/health)..."
            $healthy = $false
            for ($i = 1; $i -le 15; $i++) {
                try {
                    $resp = Invoke-RestMethod -Uri "http://localhost:3000/health" -TimeoutSec 2
                    if ($resp.status -eq "ok") {
                        Write-Log "stream-core operativo en http://localhost:3000/health"
                        $healthy = $true
                        break
                    }
                }
                catch {
                    Start-Sleep -Seconds 2
                }
            }
            if (-not $healthy) {
                Write-Warning "stream-core aún no responde en http://localhost:3000/health. Revisa 'docker compose logs stream-core'."
            }
        }
    }
    finally {
        Pop-Location
    }
}

function Invoke-Stop {
    Write-Log "Deteniendo contenedores de AdventureWorks Live Pulse..."
    Assert-Command "docker"
    Push-Location $RootDir
    try {
        Invoke-Checked "docker" @("compose", "down")
    }
    finally {
        Pop-Location
    }
}

# ------------------------------------------------------------------------------
# MAIN
# ------------------------------------------------------------------------------
switch ($Action) {
    "build"  { Invoke-Build }
    "test"   { Invoke-Tests }
    "deploy" { Invoke-Deploy }
    "stop"   { Invoke-Stop }
    "all" {
        Invoke-Build
        Invoke-Tests
        Invoke-Deploy
    }
}

Write-Log "Operación '$Action' (Target='$Target') finalizada correctamente."
