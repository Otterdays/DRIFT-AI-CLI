@echo off
:: Clean build artifacts
echo Cleaning Drift build artifacts...

cd /d "%~dp0.."

if exist "dist" rmdir /s /q "dist"
if exist "renderer\target" rmdir /s /q "renderer\target"

echo [OK] Clean complete.
pause
