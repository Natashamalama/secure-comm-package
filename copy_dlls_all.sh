#!/bin/bash
# Shell script to copy SecureComm DLLs to all binding output directories (Linux/macOS)
set -e
SRC="build/Release"
DLLS=(secure_comm_capi.dll secure_comm_core.dll)
TARGETS=(bindings/nodejs bindings/python bindings/csharp/examples/ConsoleApp)

for dll in "${DLLS[@]}"; do
  for target in "${TARGETS[@]}"; do
    echo "Copying $dll to $target"
    cp -f "$SRC/$dll" "$target/"
  done
done
echo "All DLLs copied successfully."
