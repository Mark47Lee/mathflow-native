param([switch]$UseProject)
$ErrorActionPreference = 'Stop'
# Use an independent venv. Do not install packages into system Python or Classic MathFlow.
$requirements = Join-Path $PSScriptRoot 'requirements.txt'
if (!(Test-Path $requirements)) { $requirements = Join-Path $PSScriptRoot '..\engine\requirements.txt' }
$root = if ($UseProject) { Join-Path $PSScriptRoot '..\engine\.venv' } else { Join-Path $env:LOCALAPPDATA 'com.mathflow.native\engine\venv' }
py -3.12 -m venv $root
if ($LASTEXITCODE -ne 0) { throw 'Python 3.12 installation failed' }
$python = Join-Path $root 'Scripts\python.exe'
& $python -m pip install -r $requirements
if ($LASTEXITCODE -ne 0) { throw 'Dependency installation failed' }
& $python -c "from paddleocr import FormulaRecognition; print('Engine OK')"
if ($LASTEXITCODE -ne 0) { throw 'PaddleOCR import failed' }
Write-Host "Engine ready: $python"
