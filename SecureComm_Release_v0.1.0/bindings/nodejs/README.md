# Node.js Binding for SecureComm

This package provides Node.js bindings for the SecureComm cryptographic communication library, enabling secure key exchange, encryption, and decryption using the native Rust/C core via FFI.

## Features
- Secure session creation and destruction
- Public key retrieval
- ECDH shared secret computation
- Authenticated encryption and decryption
- Automatic memory management for native buffers
- Detailed error handling

## Prerequisites
- Node.js v14+
- Pre-built native DLLs (`secure_comm_capi.dll`, `secure_comm_core.dll`) in `build/Release/` or copied to the binding directory
- [koffi](https://github.com/koffi-org/koffi) (FFI library for Node.js)

## Installation
```
npm install koffi
```

Copy the DLLs to the appropriate location (see below) or ensure they are in your PATH.

## Usage Example
```js
const { initialize, deinitialize, SecureSession } = require('./index');

initialize();
const alice = new SecureSession();
const bob   = new SecureSession();

const alicePub = alice.getPublicKey();
const bobPub   = bob.getPublicKey();

alice.computeSharedSecret(bobPub);
bob.computeSharedSecret(alicePub);

const { ciphertext, nonce } = alice.encrypt(Buffer.from('hello world'));
const plaintext = bob.decrypt(ciphertext, nonce);
console.log('Decrypted:', plaintext.toString());

alice.destroy();
bob.destroy();
deinitialize();
```

## DLL Search Paths
The binding attempts to load `secure_comm_capi.dll` from:
- `../../build/Release/secure_comm_capi.dll`
- `../../secure_comm_capi.dll`
- `./examples/secure_comm_capi.dll`
- Current working directory

## API Reference
### `initialize()` / `deinitialize()`
Initialize or deinitialize the native library. Must be called before/after using sessions.

### `SecureSession`
Represents a secure communication session.

#### Methods:
- `getPublicKey()`: Returns a Buffer with the session's public key.
- `computeSharedSecret(peerKey: Buffer)`: Computes the shared secret using the peer's public key.
- `encrypt(plaintext: Buffer | string)`: Encrypts data, returns `{ ciphertext: Buffer, nonce: Buffer }`.
- `decrypt(ciphertext: Buffer, nonce: Buffer)`: Decrypts data, returns a Buffer.
- `destroy()`: Frees the session and native resources.

## Error Handling
All errors throw `SecureCommError` with a descriptive message and error code.

## Development
- See `index.js` for FFI implementation details.
- Debug output is printed to stderr for pointer and buffer tracing.

## License
See [LICENSE](../../LICENSE).
