# Minimal Python example for SecureComm validation
import sys
import os
from pathlib import Path

# Ensure ../src is in sys.path for local dev/test
src_path = Path(__file__).parent.parent / 'src'
if str(src_path) not in sys.path:
    sys.path.insert(0, str(src_path))

try:
    import secure_comm_py as sc
except ImportError:
    print('ERROR: Could not import secure_comm_py. Make sure src/secure_comm_py exists or install the package.')
    sys.exit(1)

def main():
    sc.initialize()
    alice = sc.SecureSession()
    bob   = sc.SecureSession()

    # Exchange public keys
    alice_pub = alice.get_public_key()
    bob_pub   = bob.get_public_key()
    alice.compute_shared_secret(bob_pub)
    bob.compute_shared_secret(alice_pub)

    # Encrypt and decrypt a message
    msg = b'Hello, Bob!'
    ciphertext, nonce = alice.encrypt(msg)
    decrypted = bob.decrypt(ciphertext, nonce)
    print('Decrypted:', decrypted.decode())

    # Sessions will be automatically cleaned up when they go out of scope
    sc.deinitialize()

if __name__ == '__main__':
    main()
