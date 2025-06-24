@echo off
setlocal
set SRC_DIR=%~dp0..\..\..\..\build\Release
set DST_DIR=%~dp0bin\Debug\net8.0
if not exist "%DST_DIR%" mkdir "%DST_DIR%"
copy /Y "%SRC_DIR%\secure_comm_capi.dll" "%DST_DIR%\secure_comm_capi.dll"
copy /Y "%SRC_DIR%\secure_comm_core.dll" "%DST_DIR%\secure_comm_core.dll"
echo DLLs copied to %DST_DIR%
