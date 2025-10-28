@echo off
title Iniciando Sistema Financeiro

echo ====================================
echo   Iniciando Sistema Financeiro
echo ====================================
echo.

echo [1/4] Verificando Python...
python --version >nul 2>&1
if errorlevel 1 (
    echo ERRO: Python nao encontrado! Instale Python 3.11+ e tente novamente.
    pause
    exit /b 1
)

echo [2/4] Verificando Node.js...
node --version >nul 2>&1
if errorlevel 1 (
    echo ERRO: Node.js nao encontrado! Instale Node.js 18+ e tente novamente.
    pause
    exit /b 1
)

echo [3/4] Iniciando Backend...
cd /d "%~dp0backend"
if not exist venv (
    echo Criando ambiente virtual...
    python -m venv venv
)

call venv\Scripts\activate.bat
pip install -r requirements.txt >nul 2>&1
start "Backend Flask" cmd /k "python app.py"

echo [4/4] Iniciando Frontend...
cd /d "%~dp0frontend"
if not exist node_modules (
    echo Instalando dependencias do frontend...
    npm install
)

start "Frontend React" cmd /k "npm start"

echo.
echo ====================================
echo Sistema iniciado com sucesso!
echo Backend: http://localhost:5000
echo Frontend: http://localhost:3000
echo ====================================
echo.
echo Pressione qualquer tecla para abrir o navegador...
pause >nul

start http://localhost:3000

echo Sistema pronto para uso! Feche esta janela para encerrar.
pause