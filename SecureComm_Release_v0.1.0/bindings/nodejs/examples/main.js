const { initialize, deinitialize, SecureSession } = require('../index');

function printHex(buf) {
    return buf.toString('hex');
}

try {
    console.log('[Node Example] Initializing library...');
    initialize();

    console.log('[Node Example] Creating Alice and Bob sessions...');
    const alice = new SecureSession();
    const bob = new SecureSession();

    console.log('[Node Example] Getting Alice public key...');
    const alicePub = alice.getPublicKey();
    console.log('Alice public key:', printHex(alicePub), 'len:', alicePub.length);
    if (alicePub.length !== 32) throw new Error('Alice public key is not 32 bytes!');

    console.log('[Node Example] Getting Bob public key...');
    const bobPub = bob.getPublicKey();
    console.log('Bob public key:  ', printHex(bobPub), 'len:', bobPub.length);
    if (bobPub.length !== 32) throw new Error('Bob public key is not 32 bytes!');

    console.log('[Node Example] Computing shared secrets (Alice)...');
    console.log('  [DEBUG] Alice uses Bob pub:', printHex(bobPub));
    alice.computeSharedSecret(bobPub);
    console.log('[Node Example] Computing shared secrets (Bob)...');
    console.log('  [DEBUG] Bob uses Alice pub:', printHex(alicePub));
    bob.computeSharedSecret(alicePub);

    console.log('[Node Example] Encrypting message from Alice to Bob...');
    const plaintextA = Buffer.from('Hello from Alice!');
    const { ciphertext: ctA, nonce: nonceA } = alice.encrypt(plaintextA);
    console.log('Ciphertext:', printHex(ctA), 'len:', ctA.length);
    console.log('Nonce:     ', printHex(nonceA), 'len:', nonceA.length);

    console.log('[Node Example] Bob decrypts the message...');
    const decryptedA = bob.decrypt(ctA, nonceA);
    console.log('Decrypted:', decryptedA.toString());
    console.log('Decryption correct:', decryptedA.equals(plaintextA));

    console.log('[Node Example] Encrypting message from Bob to Alice...');
    const plaintextB = Buffer.from('Hi Alice, this is Bob!');
    const { ciphertext: ctB, nonce: nonceB } = bob.encrypt(plaintextB);
    console.log('Ciphertext:', printHex(ctB), 'len:', ctB.length);
    console.log('Nonce:     ', printHex(nonceB), 'len:', nonceB.length);

    console.log('[Node Example] Alice decrypts the message...');
    const decryptedB = alice.decrypt(ctB, nonceB);
    console.log('Decrypted:', decryptedB.toString());
    console.log('Decryption correct:', decryptedB.equals(plaintextB));

    console.log('[Node Example] Cleaning up...');
    alice.destroy();
    bob.destroy();
    deinitialize();

    console.log('[Node Example] Done.');
} catch (err) {
    console.error('[Node Example] ERROR:', err && err.stack ? err.stack : err);
    process.exit(1);
}

// --- Async demo ---
async function mainAsync() {
    console.log('\n[Node Example] === ASYNC API DEMO ===');
    initialize();
    const alice = new SecureSession();
    const bob = new SecureSession();

    console.log('[Async] Getting Alice public key...');
    const alicePub = await alice.getPublicKeyAsync();
    console.log('Alice public key:', printHex(alicePub), 'len:', alicePub.length);

    console.log('[Async] Getting Bob public key...');
    const bobPub = await bob.getPublicKeyAsync();
    console.log('Bob public key:  ', printHex(bobPub), 'len:', bobPub.length);

    console.log('[Async] Computing shared secrets (Alice)...');
    await alice.computeSharedSecretAsync(bobPub);
    console.log('[Async] Computing shared secrets (Bob)...');
    await bob.computeSharedSecretAsync(alicePub);

    console.log('[Async] Encrypting message from Alice to Bob...');
    const plaintextA = Buffer.from('Hello from Alice!');
    const { ciphertext: ctA, nonce: nonceA } = await alice.encryptAsync(plaintextA);
    console.log('Ciphertext:', printHex(ctA), 'len:', ctA.length);
    console.log('Nonce:     ', printHex(nonceA), 'len:', nonceA.length);

    console.log('[Async] Bob decrypts the message...');
    const decryptedA = await bob.decryptAsync(ctA, nonceA);
    console.log('Decrypted:', decryptedA.toString());
    console.log('Decryption correct:', decryptedA.equals(plaintextA));

    console.log('[Async] Encrypting message from Bob to Alice...');
    const plaintextB = Buffer.from('Hi Alice, this is Bob!');
    const { ciphertext: ctB, nonce: nonceB } = await bob.encryptAsync(plaintextB);
    console.log('Ciphertext:', printHex(ctB), 'len:', ctB.length);
    console.log('Nonce:     ', printHex(nonceB), 'len:', nonceB.length);

    console.log('[Async] Alice decrypts the message...');
    const decryptedB = await alice.decryptAsync(ctB, nonceB);
    console.log('Decrypted:', decryptedB.toString());
    console.log('Decryption correct:', decryptedB.equals(plaintextB));

    console.log('[Async] Cleaning up...');
    alice.destroy();
    bob.destroy();
    deinitialize();
    console.log('[Async] Done.');
}

// Run async demo after sync demo
mainAsync().catch(err => {
    console.error('[Async Example] ERROR:', err && err.stack ? err.stack : err);
    process.exit(1);
});
