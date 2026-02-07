@echo off
:: Drift Build Script - Compiles release binaries
title Drift Build
cls
echo.
echo   ╔═══════════════════════════════════════╗
echo   ║       DRIFT - Release Build           ║
echo   ╚═══════════════════════════════════════╝
echo.

set BUILD_DIR=%~dp0..\dist
set RENDERER_DIR=%~dp0..\renderer
set AGENT_DIR=%~dp0..\agent

:: Create dist folder
if not exist "%BUILD_DIR%" mkdir "%BUILD_DIR%"
if not exist "%BUILD_DIR%\agent" mkdir "%BUILD_DIR%\agent"

echo [1/3] Building Renderer (Rust release)...
cd /d "%RENDERER_DIR%"
cargo build --release
if %errorlevel% neq 0 (
    echo [ERROR] Renderer build failed!
    pause
    exit /b 1
)

:: Copy renderer binary
copy /Y "%RENDERER_DIR%\target\release\drift-renderer.exe" "%BUILD_DIR%\" >nul
echo       [OK] drift-renderer.exe

echo.
echo [2/3] Bundling Agent (Deno compile)...
cd /d "%AGENT_DIR%"
deno compile --allow-net --allow-read --allow-env --output "%BUILD_DIR%\drift-agent.exe" src/main.ts
if %errorlevel% neq 0 (
    echo [ERROR] Agent compile failed!
    pause
    exit /b 1
)
echo       [OK] drift-agent.exe

echo.
echo [3/3] Creating launcher...
copy /Y "%~dp0drift.bat" "%BUILD_DIR%\" >nul
echo       [OK] drift.bat

echo.
echo ═══════════════════════════════════════════
echo   BUILD COMPLETE!
echo   Output: %BUILD_DIR%
echo.
echo   Files:
dir /b "%BUILD_DIR%\*.exe" 2>nul
echo   drift.bat
echo ═══════════════════════════════════════════
pause
