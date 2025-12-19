# Cross-language demo: Python encrypts, then we'll decrypt with Node.js
import sys
import os
from pathlib import Path
import json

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
    print("🐍 Python: Starting encryption demo...")
    sc.initialize()
    
    # Create Alice (Python side)
    alice = sc.SecureSession()
    alice_pub = alice.get_public_key()
    
    print(f"🐍 Python: Alice's public key: {alice_pub.hex()[:16]}...")
    
    # For demo: use a fixed Bob's key (you'd normally exchange this)
    # This simulates the key exchange that would happen between Python and Node.js
    bob_pub_hex = "62442d65e103985161f660327020fa00b84cead537cf34c3b16b6c9366b58b5b"  # Example
    bob_pub = bytes.fromhex(bob_pub_hex)
    
    alice.compute_shared_secret(bob_pub)
    
    # Encrypt a message
    message = "Hello from Python! 🐍".encode('utf-8')
    ciphertext, nonce = alice.encrypt(message)
    
    print(f"🐍 Python: Encrypted message")
    print(f"🐍 Python: Ciphertext: {ciphertext.hex()}")
    print(f"🐍 Python: Nonce: {nonce.hex()}")
    
    # Save for Node.js to decrypt
    data = {
        "alice_pubkey": alice_pub.hex(),
        "ciphertext": ciphertext.hex(),
        "nonce": nonce.hex(),
        "message": "Hello from Python! 🐍"
    }
    
    with open("python_encrypted.json", "w") as f:
        json.dump(data, f, indent=2)
    
    print("🐍 Python: Saved encrypted data to python_encrypted.json")
    print("🐍 Python: Node.js can now decrypt this! 🚀")
    
    sc.deinitialize()

if __name__ == '__main__':
    main()
