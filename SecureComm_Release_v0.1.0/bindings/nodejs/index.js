// bindings/nodejs/index.js
const koffi = require('koffi');
const path  = require('path');

// --- Error Handling ---
class SecureCommError extends Error {
  constructor(message, code) {
    super(message);
    this.name = 'SecureCommError';
    this.code = code;
  }
}

const ERROR_MESSAGES = {
  0:  'Success',
  1:  'Initialization Error',
  2:  'Deinitialization Error',
  3:  'Session Creation Error',
  4:  'Session Free Error',
  5:  'Key Exchange Error',
  6:  'Encryption Error',
  7:  'Decryption Error',
  8:  'Integrity Error',
  9:  'Invalid Input',
  10: 'Memory Allocation Error',
  11: 'Session Not Initialized',
  12: 'Randomness Error',
};

function check(code, msg) {
  if (code !== 0) {
    const err = ERROR_MESSAGES[code] || 'Unknown error code';
    throw new SecureCommError(`${msg}: ${err}`, code);
  }
}

// --- Load the DLL ---
const DLL_NAME  = 'secure_comm_capi.dll';
const DLL_PATHS = [
  path.resolve(__dirname, '..', '..', 'build', 'Release', DLL_NAME),
  path.resolve(__dirname, '..', '..', DLL_NAME),
  path.resolve(__dirname, 'examples', DLL_NAME),
  DLL_NAME,
];

let lib = null;
for (const p of DLL_PATHS) {
  try {
    lib = koffi.load(p);
    console.log(`[secure_comm_node] Loaded from: ${p}`);
    break;
  } catch {}
}
if (!lib) throw new Error(`Could not load ${DLL_NAME}`);

// --- FFI Signatures ---
const SC_Initialize          = lib.func('SC_Initialize',          'uint32', []);
const SC_Deinitialize        = lib.func('SC_Deinitialize',        'uint32', []);
const SC_CreateSession       = lib.func('SC_CreateSession',       'void*',  []);
const SC_DestroySession      = lib.func('SC_DestroySession',      'uint32', ['void*']);
const SC_GetPublicKey        = lib.func('SC_GetPublicKey',        'uint32', ['void*','uint8**','size_t*']);
const SC_ComputeSharedSecret = lib.func('SC_ComputeSharedSecret', 'uint32', ['void*','uint8*','size_t']);
const SC_Encrypt             = lib.func('SC_Encrypt',              'uint32', ['void*','uint8*','size_t','uint8**','size_t*','uint8*','size_t']);
const SC_Decrypt             = lib.func('SC_Decrypt',              'uint32', ['void*','uint8*','size_t','uint8*','size_t','uint8**','size_t*']);
const SC_FreeBytes           = lib.func('SC_FreeBytes',            'uint32', ['void*']);

/**
 * Decode the raw pointer out‐param buffer and length, view the memory, then copy.
 */
function decodeAndCopy(ptrBuf, lenNum) {
  const rawPtr = ptrBuf.length === 8
    ? ptrBuf.readBigUInt64LE(0)
    : BigInt(ptrBuf.readUInt32LE(0));
  const ptrObj = koffi.decode(ptrBuf, 'void *');
  const view   = koffi.view(ptrObj, lenNum);
  const buffer = Buffer.alloc(lenNum);
  for (let i = 0; i < lenNum; ++i) buffer[i] = view[i];
  return { buffer, rawPtr };
}

class SecureSession {
  constructor() {
    this._handle  = SC_CreateSession();
    if (!this._handle) throw new SecureCommError('Session creation failed', 3);
    this._ptrSize = koffi.sizeof('void *');
    this._lenSize = koffi.sizeof('size_t');
  }

  destroy() {
    if (this._handle) {
      check(SC_DestroySession(this._handle), 'DestroySession failed');
      this._handle = null;
    }
  }

  getPublicKey() {
    const ptrBuf = Buffer.alloc(this._ptrSize);
    const lenBuf = Buffer.alloc(this._lenSize);

    check(SC_GetPublicKey(this._handle, ptrBuf, lenBuf), 'GetPublicKey failed');

    // —— JS DEBUG START —__
    console.error('[JS DEBUG][getPublicKey] ptrBuf:', ptrBuf);
    console.error('[JS DEBUG][getPublicKey] lenBuf:', lenBuf);

    const rawPtr = this._ptrSize === 8
      ? ptrBuf.readBigUInt64LE(0)
      : BigInt(ptrBuf.readUInt32LE(0));
    const rawLen = this._lenSize === 8
      ? lenBuf.readBigUInt64LE(0)
      : BigInt(lenBuf.readUInt32LE(0));

    console.error(
      `[JS DEBUG][getPublicKey] rawPtr=0x${rawPtr.toString(16)} rawLen=${rawLen}`
    );

    const ptrObj = koffi.decode(ptrBuf, 'void *');
    const view   = koffi.view(ptrObj, Number(rawLen));
    const buf    = Buffer.from(view);
    console.error(
      '[JS DEBUG][getPublicKey] buf.length =', buf.length
    );
    console.error(
      '[JS DEBUG][getPublicKey] firstBytes =',
      Array.from(buf.slice(0,8))
           .map(b=>b.toString(16).padStart(2,'0'))
           .join(' ')
    );
    // —— JS DEBUG END —__

    SC_FreeBytes(Number(rawPtr));
    return buf;
  }

  computeSharedSecret(peerKey) {
    if (!Buffer.isBuffer(peerKey) || peerKey.length !== 32) {
      throw new TypeError('peerKey must be a 32-byte Buffer');
    }
    check(
      SC_ComputeSharedSecret(this._handle, peerKey, peerKey.length),
      'ComputeSharedSecret failed'
    );
  }

  encrypt(plaintext) {
    const data   = Buffer.from(plaintext);
    const ptrBuf = Buffer.alloc(this._ptrSize);
    const lenBuf = Buffer.alloc(this._lenSize);
    const nonce  = Buffer.alloc(12);

    check(
      SC_Encrypt(
        this._handle, data, data.length,
        ptrBuf, lenBuf,
        nonce, nonce.length
      ),
      'Encrypt failed'
    );

    // —— JS DEBUG START —__
    console.error('[JS DEBUG][encrypt] ptrBuf:', ptrBuf);
    console.error('[JS DEBUG][encrypt] lenBuf:', lenBuf);
    const rawPtr_e = this._ptrSize === 8
      ? ptrBuf.readBigUInt64LE(0)
      : BigInt(ptrBuf.readUInt32LE(0));
    const rawLen_e = this._lenSize === 8
      ? lenBuf.readBigUInt64LE(0)
      : BigInt(lenBuf.readUInt32LE(0));
    console.error(
      `[JS DEBUG][encrypt] rawPtr=0x${rawPtr_e.toString(16)} rawLen=${rawLen_e}`
    );
    const ptrObj_e = koffi.decode(ptrBuf, 'void *');
    const view_e   = koffi.view(ptrObj_e, Number(rawLen_e));
    const buf_e    = Buffer.from(view_e);
    console.error(
      '[JS DEBUG][encrypt] firstBytes =',
      Array.from(buf_e.slice(0,8))
           .map(b=>b.toString(16).padStart(2,'0'))
           .join(' ')
    );
    // —— JS DEBUG END —__

    SC_FreeBytes(Number(rawPtr_e));
    return { ciphertext: buf_e, nonce };
  }

  decrypt(ciphertext, nonce) {
    const ctBuf  = Buffer.from(ciphertext);
    const nBuf   = Buffer.from(nonce);
    const ptrBuf = Buffer.alloc(this._ptrSize);
    const lenBuf = Buffer.alloc(this._lenSize);

    check(
      SC_Decrypt(
        this._handle,
        ctBuf, ctBuf.length,
        nBuf, nBuf.length,
        ptrBuf, lenBuf
      ),
      'Decrypt failed'
    );

    // —— JS DEBUG START —__
    console.error('[JS DEBUG][decrypt] ptrBuf:', ptrBuf);
    console.error('[JS DEBUG][decrypt] lenBuf:', lenBuf);
    const rawPtr_d = this._ptrSize === 8
      ? ptrBuf.readBigUInt64LE(0)
      : BigInt(ptrBuf.readUInt32LE(0));
    const rawLen_d = this._lenSize === 8
      ? lenBuf.readBigUInt64LE(0)
      : BigInt(lenBuf.readUInt32LE(0));
    console.error(
      `[JS DEBUG][decrypt] rawPtr=0x${rawPtr_d.toString(16)} rawLen=${rawLen_d}`
    );
    const ptrObj_d = koffi.decode(ptrBuf, 'void *');
    const view_d   = koffi.view(ptrObj_d, Number(rawLen_d));
    const buf_d    = Buffer.from(view_d);
    console.error(
      '[JS DEBUG][decrypt] firstBytes =',
      Array.from(buf_d.slice(0,8))
           .map(b=>b.toString(16).padStart(2,'0'))
           .join(' ')
    );
    // —— JS DEBUG END —__

    SC_FreeBytes(Number(rawPtr_d));
    return buf_d;
  }
}

module.exports = {
  initialize:   () => check(SC_Initialize(),   'Library initialization failed'),
  deinitialize: () => check(SC_Deinitialize(), 'Library deinitialization failed'),
  SecureSession,
  SecureCommError,
};
