@echo off
:: Drift Development Mode - Runs both renderer and agent with hot reload
title Drift Dev Mode
cls
echo.
echo   ╔═══════════════════════════════════════╗
echo   ║       DRIFT - Dev Mode                ║
echo   ║       Flow state, actualized.         ║
echo   ╚═══════════════════════════════════════╝
echo.

:: Check dependencies
where cargo >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Rust/Cargo not found. Install from https://rustup.rs
    pause
    exit /b 1
)

where deno >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Deno not found. Install from https://deno.land
    pause
    exit /b 1
)

echo [OK] Dependencies found
echo.

:: Start agent in background
echo [1/2] Starting Agent Host (Deno)...
start "Drift Agent" cmd /c "cd /d %~dp0..\agent && deno task dev"

:: Small delay to let agent start
timeout /t 2 /nobreak >nul

:: Run renderer (foreground)
echo [2/2] Starting Renderer (Rust)...
cd /d %~dp0..\renderer
cargo run

:: When renderer exits, cleanup
echo.
echo [Drift] Renderer closed. Shutting down...
taskkill /FI "WINDOWTITLE eq Drift Agent" >nul 2>&1
