# Script para iniciar o Sistema Financeiro
# Execute este script com um duplo clique ou via PowerShell

Write-Host "====================================" -ForegroundColor Cyan
Write-Host "  Iniciando Sistema Financeiro" -ForegroundColor Cyan
Write-Host "====================================" -ForegroundColor Cyan
Write-Host ""

# Verificar Python
Write-Host "[1/4] Verificando Python..." -ForegroundColor Yellow
try {
    $pythonVersion = python --version 2>&1
    Write-Host "Python encontrado: $pythonVersion" -ForegroundColor Green
} catch {
    Write-Host "ERRO: Python não encontrado! Instale Python 3.11+ e tente novamente." -ForegroundColor Red
    Read-Host "Pressione Enter para sair"
    exit 1
}

# Verificar Node.js
Write-Host "[2/4] Verificando Node.js..." -ForegroundColor Yellow
try {
    $nodeVersion = node --version 2>&1
    Write-Host "Node.js encontrado: $nodeVersion" -ForegroundColor Green
} catch {
    Write-Host "ERRO: Node.js não encontrado! Instale Node.js 18+ e tente novamente." -ForegroundColor Red
    Read-Host "Pressione Enter para sair"
    exit 1
}

# Iniciar Backend
Write-Host "[3/4] Iniciando Backend..." -ForegroundColor Yellow
$backendPath = Join-Path $PSScriptRoot "backend"
Set-Location $backendPath

if (-not (Test-Path "venv")) {
    Write-Host "Criando ambiente virtual..." -ForegroundColor Blue
    python -m venv venv
}

# Ativar ambiente virtual e instalar dependências
& ".\venv\Scripts\Activate.ps1"
pip install -r requirements.txt | Out-Null

# Iniciar backend em nova janela
Start-Process cmd -ArgumentList "/k", "python app.py" -WindowStyle Normal

# Iniciar Frontend
Write-Host "[4/4] Iniciando Frontend..." -ForegroundColor Yellow
$frontendPath = Join-Path $PSScriptRoot "frontend"
Set-Location $frontendPath

if (-not (Test-Path "node_modules")) {
    Write-Host "Instalando dependências do frontend..." -ForegroundColor Blue
    npm install
}

# Iniciar frontend em nova janela
Start-Process cmd -ArgumentList "/k", "npm start" -WindowStyle Normal

Write-Host ""
Write-Host "====================================" -ForegroundColor Green
Write-Host "Sistema iniciado com sucesso!" -ForegroundColor Green
Write-Host "Backend: http://localhost:5000" -ForegroundColor White
Write-Host "Frontend: http://localhost:3000" -ForegroundColor White
Write-Host "====================================" -ForegroundColor Green
Write-Host ""

Read-Host "Pressione Enter para abrir o navegador"
Start-Process "http://localhost:3000"

Write-Host "Sistema pronto para uso! Feche esta janela para encerrar." -ForegroundColor Cyan
Read-Host "Pressione Enter para sair"