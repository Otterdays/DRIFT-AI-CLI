@echo off
:: Drift Launcher - This is what ships to users
:: Place this alongside drift-renderer.exe and drift-agent.exe

setlocal
cd /d "%~dp0"

:: Check binaries exist
if not exist "drift-renderer.exe" (
    echo [ERROR] drift-renderer.exe not found. Run build.bat first.
    pause
    exit /b 1
)
if not exist "drift-agent.exe" (
    echo [ERROR] drift-agent.exe not found. Run build.bat first.
    pause
    exit /b 1
)

:: Start agent (hidden window)
start "" /B drift-agent.exe

:: Small delay for agent init
timeout /t 1 /nobreak >nul

:: Run renderer (takes over terminal)
drift-renderer.exe

:: Cleanup agent on exit
taskkill /IM drift-agent.exe /F >nul 2>&1
