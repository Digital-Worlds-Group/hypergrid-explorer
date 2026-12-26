@echo off
setlocal DisableDelayedExpansion
rem HGE Tools entry point: keyboard menus, PR tracking and release management.
rem Load scripts\tools\hge-tools.ps1 from the repository or the project folder;
rem those scripts reopen the menu automatically after a tools update.
rem Alone in a folder, download the installer and install the project there.
rem (goto rather than ( ) blocks: a path with a parenthesis would break a block)
title HGE Tools
cd /d "%~dp0"
rem Started from PowerShell 7, cmd hands down its module paths, and Windows
rem PowerShell then misses cmdlets such as Get-FileHash. It rebuilds this
rem variable when it is empty; setlocal keeps the change inside this launcher.
set "PSModulePath="
if exist "%~dp0scripts\tools\hge-tools.ps1" goto repo
if exist "%~dp0hge-viewer\scripts\tools\hge-tools.ps1" goto project
powershell -NoProfile -ExecutionPolicy Bypass -Command "$f = Join-Path $env:TEMP 'hge-setup.ps1'; irm https://raw.githubusercontent.com/Digital-Worlds-Group/hypergrid-explorer/main/scripts/setup.ps1 -OutFile $f; & $f"
set "HgeToolsExitCode=%errorlevel%"
pause
exit /b %HgeToolsExitCode%
:repo
set "HgeToolsScript=%~dp0scripts\tools\hge-tools.ps1"
goto launch
:project
set "HgeToolsScript=%~dp0hge-viewer\scripts\tools\hge-tools.ps1"
:launch
powershell -NoProfile -ExecutionPolicy Bypass -File "%HgeToolsScript%" %*
exit /b %errorlevel%
