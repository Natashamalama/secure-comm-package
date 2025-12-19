// Cross-language demo: Node.js decrypts what Python encrypted
const fs = require('fs');
const { initialize, deinitialize, SecureSession } = require('../index');

try {
  console.log('🟨 Node.js: Starting decryption demo...');
  
  // Load data encrypted by Python
  if (!fs.existsSync('../python/examples/python_encrypted.json')) {
    console.log('❌ Node.js: No python_encrypted.json found. Run Python demo first!');
    process.exit(1);
  }
  
  const data = JSON.parse(fs.readFileSync('../python/examples/python_encrypted.json', 'utf8'));
  
  console.log('🟨 Node.js: Loaded encrypted data from Python');
  console.log(`🟨 Node.js: Alice's public key: ${data.alice_pubkey.substring(0, 16)}...`);
  
  initialize();
  
  // Create Bob (Node.js side)
  const bob = new SecureSession();
  const bobPub = bob.getPublicKey();
  
  console.log(`🟨 Node.js: Bob's public key: ${bobPub.toString('hex').substring(0, 16)}...`);
  
  // Compute shared secret with Alice's key
  const alicePubkey = Buffer.from(data.alice_pubkey, 'hex');
  bob.computeSharedSecret(alicePubkey);
  
  // Decrypt the message from Python
  const ciphertext = Buffer.from(data.ciphertext, 'hex');
  const nonce = Buffer.from(data.nonce, 'hex');
  
  const decrypted = bob.decrypt(ciphertext, nonce);
  
  console.log('🟨 Node.js: ✅ Successfully decrypted Python message!');
  console.log(`🟨 Node.js: Decrypted: "${decrypted.toString('utf8')}"`);
  console.log('🟨 Node.js: 🎉 Cross-language crypto works!');
  
  bob.destroy();
  deinitialize();
  
} catch (err) {
  console.error('❌ Node.js demo failed:', err);
  process.exit(1);
}
