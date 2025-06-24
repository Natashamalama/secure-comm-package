import threading
import time
from secure_comm_py import binding
import traceback
import sys
import threading as th

print(f"[DEBUG] Starting async_example.py (main thread: {th.current_thread().name})")

init_code = binding.initialize()
print(f"[DEBUG] binding.initialize() returned: {init_code}")

try:
    alice = binding.SecureSession()
    print(f"[DEBUG] Alice session handle: {getattr(alice, '_handle', None)}")
    bob = binding.SecureSession()
    print(f"[DEBUG] Bob session handle: {getattr(bob, '_handle', None)}")
    alice_pub = alice.get_public_key()
    print(f"[DEBUG] Alice public key: {alice_pub}")
    bob_pub = bob.get_public_key()
    print(f"[DEBUG] Bob public key: {bob_pub}")
    alice.compute_shared_secret(bob_pub)
    bob.compute_shared_secret(alice_pub)
    plaintext = b"Async hello from Alice!"
    ciphertext, nonce = alice.encrypt(plaintext)

    # Async decrypt test
    result = {}
    done = threading.Event()

    def on_success(decrypted):
        try:
            print(f"[PY ASYNC] Success callback running in thread: {th.current_thread().name}")
            result['decrypted'] = decrypted  # Store the decrypted bytes so main thread sees it
        except Exception as e:
            traceback.print_exc()
        finally:
            done.set()
            sys.stdout.flush()

    def on_error(error_code):
        try:
            print(f"[PY ASYNC] Error callback running in thread: {th.current_thread().name}")
            print("[PY ASYNC] Minimal error callback invoked.")
        except Exception as e:
            print("[PY ASYNC] Exception in minimal error_cb:")
            traceback.print_exc()
        finally:
            done.set()
            print("[PY ASYNC] Minimal error callback: done.set() called (finally block)")
            sys.stdout.flush()
            print("[PY ASYNC] Minimal error callback: returning now")

    print("[DEBUG] Calling bob.decrypt_async...")
    bob.decrypt_async(ciphertext, nonce, on_success, on_error)

    # Wait for callback (with timeout)
    print(f"[DEBUG] Main thread before wait: {th.current_thread().name}")
    if not done.wait(timeout=10.0):
        print("[PY ASYNC] Timeout waiting for async callback!")
        print(f"[PY ASYNC] result after wait: {result}")
        sys.stdout.flush()
        print("[PY ASYNC] Exiting with code 1 (timeout)")
        sys.exit(1)
    print(f"[PY ASYNC] done.is_set(): {done.is_set()}")
    print(f"[PY ASYNC] result after wait: {result}")
    sys.stdout.flush()
    if 'decrypted' in result:
        print(f"[PY ASYNC] Decrypted value (repr): {repr(result.get('decrypted'))}")
        print(f"[PY ASYNC] Plaintext (repr): {repr(plaintext)}")
        print(f"[PY ASYNC] Decrypted value (list): {list(result.get('decrypted', b''))}")
        print(f"[PY ASYNC] Plaintext (list): {list(plaintext)}")
        print(f"[PY ASYNC] Decrypted value (type): {type(result.get('decrypted'))} len={len(result.get('decrypted', b''))}")
        print(f"[PY ASYNC] Plaintext (type): {type(plaintext)} len={len(plaintext)}")
        sys.stdout.flush()
        if result['decrypted'] == plaintext:
            print("[PY ASYNC] Async decrypt test: PASS")
            sys.stdout.flush()
            print("[PY ASYNC] Exiting with code 0 (PASS)")
            sys.exit(0)
        else:
            print("[PY ASYNC] Async decrypt test: FAIL (mismatch)")
            # Byte-by-byte diff
            for i, (a, b) in enumerate(zip(result['decrypted'], plaintext)):
                if a != b:
                    print(f"[PY ASYNC] Mismatch at byte {i}: {a} != {b}")
            print(f"[PY ASYNC] Decrypted extra bytes: {list(result['decrypted'][len(plaintext):])}")
            print(f"[PY ASYNC] Plaintext extra bytes: {list(plaintext[len(result['decrypted']):])}")
            sys.stdout.flush()
            print("[PY ASYNC] Exiting with code 1 (mismatch)")
            sys.exit(1)
    else:
        print("[PY ASYNC] Async decrypt test: FAIL (no result)")
        print(f"[PY ASYNC] result at no result: {result}")
        sys.stdout.flush()
        print("[PY ASYNC] Exiting with code 1 (no result)")
        sys.exit(1)
    print("[PY ASYNC] Reached end of script unexpectedly!")
    sys.stdout.flush()
except Exception as e:
    print("[ERROR] Exception occurred:")
    traceback.print_exc()
    print("[PY ASYNC] Exiting with code 1 (exception)")
    sys.exit(1)
finally:
    binding.deinitialize()
