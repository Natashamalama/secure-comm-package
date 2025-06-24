@echo off
REM Batch script to copy SecureComm DLLs to all binding output directories
setlocal enabledelayedexpansion
set SRC=build\Release
set DLLS=secure_comm_capi.dll secure_comm_core.dll
set TARGETS=bindings\nodejs bindings\python bindings\csharp\examples\ConsoleApp

for %%D in (%DLLS%) do (
  for %%T in (%TARGETS%) do (
    echo Copying %%D to %%T
    copy /Y !SRC!\%%D %%T\
  )
)
echo All DLLs copied successfully.
