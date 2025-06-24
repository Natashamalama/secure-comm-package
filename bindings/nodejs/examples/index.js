// Minimal Node.js example for SecureComm validation
const { initialize, deinitialize, SecureSession } = require('../index');

try {
  initialize();
  const alice = new SecureSession();
  const bob   = new SecureSession();

  // Exchange public keys
  const alicePub = alice.getPublicKey();
  const bobPub   = bob.getPublicKey();
  alice.computeSharedSecret(bobPub);
  bob.computeSharedSecret(alicePub);

  // Encrypt and decrypt a message
  const msg = Buffer.from('Hello, Bob!');
  const { ciphertext, nonce } = alice.encrypt(msg);
  const decrypted = bob.decrypt(ciphertext, nonce);
  console.log('Decrypted:', decrypted.toString());

  alice.destroy();
  bob.destroy();
  deinitialize();
} catch (err) {
  console.error('Validation failed:', err);
  process.exit(1);
}
