# SecureComm C# Binding (.NET)

This directory contains the C#/.NET binding for the SecureComm cryptographic communication library, using P/Invoke to call the native DLL.

## Prerequisites
- .NET 6.0+ SDK
- Native DLLs (`secure_comm_capi.dll`, `secure_comm_core.dll`) in the output directory

## Building and Running

1. Build the native libraries (see main README)
2. Open `SecureComm.sln` in Visual Studio, or use `dotnet build` in the `examples/ConsoleApp` directory
3. Ensure the DLLs are copied to the output directory (see `copy_dlls.bat`)
4. Run the example app:
   ```
   cd examples/ConsoleApp
   dotnet run
   ```

## Usage Example

```csharp
using SecureComm;

SecureSession sess = new SecureSession();
byte[] pubkey = sess.GetPublicKey();
// ... exchange keys ...
sess.ComputeSharedSecret(peerPubkey);
(byte[] ciphertext, byte[] nonce) = sess.Encrypt(Encoding.UTF8.GetBytes("hello"));
byte[] plaintext = sess.Decrypt(ciphertext, nonce);
sess.Dispose();
```

## API
- `SecureSession` class: High-level session abstraction
- `GetPublicKey()`, `ComputeSharedSecret()`, `Encrypt()`, `Decrypt()`
- Implements `IDisposable` for safe cleanup
- Throws `SecureCommException` on error

## Notes
- See the main project README for build and usage details
- Example app in `examples/ConsoleApp`
