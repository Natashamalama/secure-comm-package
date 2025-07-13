# SecureComm User Guide & Interoperability Tutorial

This guide demonstrates how to use SecureComm for secure communication across Node.js, Python, and C#.

## 1. Key Exchange and Session Setup

Each participant creates a session and exchanges public keys:

**Node.js:**
```js
const { SecureSession } = require('secure_comm_node');
const alice = new SecureSession();
const alicePub = alice.getPublicKey();
// send alicePub to Bob
```

**Python:**
```python
from secure_comm import SecureSession
bob = SecureSession()
bob_pub = bob.get_public_key()
# send bob_pub to Alice
```

**C#:**
```csharp
var alice = new SecureSession();
byte[] alicePub = alice.GetPublicKey();
// send alicePub to Bob
```

After exchanging public keys, each side computes the shared secret:

**Node.js:**
```js
alice.computeSharedSecret(bobPub);
```

**Python:**
```python
bob.compute_shared_secret(alice_pub)
```

**C#:**
```csharp
alice.ComputeSharedSecret(bobPub);
```

## 2. Encrypting and Decrypting Messages

**Encrypt:**
```js
const { ciphertext, nonce } = alice.encrypt(Buffer.from('hello world'));
```
```python
ciphertext, nonce = bob.encrypt(b"hello world")
```
```csharp
(byte[] ciphertext, byte[] nonce) = alice.Encrypt(Encoding.UTF8.GetBytes("hello world"));
```

**Decrypt:**
```js
const plaintext = alice.decrypt(ciphertext, nonce);
```
```python
plaintext = bob.decrypt(ciphertext, nonce)
```
```csharp
byte[] plaintext = alice.Decrypt(ciphertext, nonce);
```

## 3. Interoperability Notes
- Public keys and ciphertexts are raw byte arrays (32 bytes for X25519 keys)
- All bindings use the same wire format
- You can exchange keys/messages between Node.js, Python, and C#
- Always free/destroy sessions when done

## 4. Performance Benchmarking

To benchmark encryption/decryption:
- Use the provided example apps in each binding
- Time multiple encrypt/decrypt operations in a loop
- Compare throughput and latency across languages

## 5. Troubleshooting
- Ensure DLLs are in the correct location for C# and Node.js
- Use debug prints to verify key/ciphertext values match across languages
- See binding READMEs and main README for build and usage help

---

For advanced usage, see the API documentation and example directories in each binding.
