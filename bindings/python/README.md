# SecureComm Python Binding

This package provides Python bindings for the SecureComm cryptographic communication library, enabling secure session management, key exchange, and authenticated encryption/decryption from Python.

## Installation

```
pip install .
```

## Usage Example

```python
from secure_comm_py import SecureSession

# Initialize library (optional, usually handled automatically)
import secure_comm_py
secure_comm_py.initialize()

# Create a session
sess = SecureSession()

# Get public key
pubkey = sess.get_public_key()

# Exchange keys with peer, then compute shared secret
sess.compute_shared_secret(peer_pubkey)

# Encrypt a message
ciphertext, nonce = sess.encrypt(b"hello world")

# Decrypt a message
plaintext = sess.decrypt(ciphertext, nonce)

# Sessions are automatically cleaned up when they go out of scope
secure_comm_py.deinitialize()
```

## API
- `SecureSession`: High-level session object
- `get_public_key()`: Returns public key as bytes
- `compute_shared_secret(peer_pubkey)`: Computes shared secret
- `encrypt(plaintext)`: Returns (ciphertext, nonce)
- `decrypt(ciphertext, nonce)`: Returns plaintext

## Notes
- All buffers are Python `bytes` objects
- Exceptions are raised on error
- See the main project README for build instructions and prerequisites
