from secure_comm_py import binding

# Initialize the library
binding.initialize()

try:
    # Alice and Bob create sessions
    alice = binding.SecureSession()
    bob = binding.SecureSession()

    # Exchange public keys
    alice_pub = alice.get_public_key()
    bob_pub = bob.get_public_key()

    # Compute shared secrets
    alice.compute_shared_secret(bob_pub)
    bob.compute_shared_secret(alice_pub)

    # Alice encrypts a message
    plaintext = b"Hello, Bob! This is Alice."
    ciphertext, nonce = alice.encrypt(plaintext)
    print(f"Ciphertext: {ciphertext.hex()}")
    print(f"Nonce: {nonce.hex()}")

    # Bob decrypts the message
    decrypted = bob.decrypt(ciphertext, nonce)
    print(f"Decrypted: {decrypted.decode()}")
    assert decrypted == plaintext
    print("Python binding test: PASS")
finally:
    binding.deinitialize()
