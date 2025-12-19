import ctypes
import os
from ctypes import c_void_p, c_uint8, c_size_t, c_uint32, POINTER, byref
import threading
import sys

# Load the DLL (adjust path as needed)
DLL_NAME = "secure_comm_capi.dll"
DLL_PATHS = [
    r"C:\Users\User\final-year\secure_comm_package\build\Release\secure_comm_capi.dll",
    os.path.join(os.path.dirname(__file__), '../../../..', 'build', 'Release', DLL_NAME),
    os.path.join(os.path.dirname(__file__), '../../../..', 'capi', 'test_app', DLL_NAME),
    DLL_NAME,  # fallback: rely on PATH
    os.path.join(os.getcwd(), DLL_NAME),  # current working directory
]

print("[secure_comm_py] Attempting to load DLL from the following paths:")
for path in DLL_PATHS:
    print("  ", path)

for path in DLL_PATHS:
    try:
        _lib = ctypes.CDLL(path)
        print(f"[secure_comm_py] Loaded DLL from: {path}")
        break
    except OSError as e:
        print(f"[secure_comm_py] Failed to load from {path}: {e}")
        continue
else:
    raise ImportError(f"Could not load {DLL_NAME} from any known location. Tried: {DLL_PATHS}")

# Error codes (should match secure_comm.h)
SC_SUCCESS = 0

class SecureCommError(Exception):
    def __init__(self, code, msg=None):
        self.code = code
        self.msg = msg or f"SecureCommError code: {code}"
        super().__init__(self.msg)

def _check(code, msg=None):
    if code != SC_SUCCESS:
        raise SecureCommError(code, msg)

# Define argument/return types for C API
_lib.SC_Initialize.restype = c_uint32
_lib.SC_Deinitialize.restype = c_uint32
_lib.SC_CreateSession.restype = c_void_p
_lib.SC_DestroySession.argtypes = [c_void_p]
_lib.SC_DestroySession.restype = c_uint32
_lib.SC_GetPublicKey.argtypes = [c_void_p, POINTER(c_void_p), POINTER(c_size_t)]
_lib.SC_GetPublicKey.restype = c_uint32
_lib.SC_ComputeSharedSecret.argtypes = [c_void_p, POINTER(c_uint8), c_size_t]
_lib.SC_ComputeSharedSecret.restype = c_uint32
_lib.SC_Encrypt.argtypes = [c_void_p, POINTER(c_uint8), c_size_t, POINTER(c_void_p), POINTER(c_size_t), POINTER(c_uint8), c_size_t]
_lib.SC_Encrypt.restype = c_uint32
_lib.SC_Decrypt.argtypes = [c_void_p, POINTER(c_uint8), c_size_t, POINTER(c_uint8), c_size_t, POINTER(c_void_p), POINTER(c_size_t)]
_lib.SC_Decrypt.restype = c_uint32
_lib.SC_FreeBytes.argtypes = [c_void_p]
_lib.SC_FreeBytes.restype = c_uint32
_lib.SC_TestAdd.argtypes = [c_uint32, c_uint32]
_lib.SC_TestAdd.restype = c_uint32
_lib.SC_GetVersion.restype = c_uint32

# Add async callback support

# Define callback types for ctypes
if os.name == "nt":
    DECRYPT_SUCCESS_CB = ctypes.WINFUNCTYPE(None, c_void_p, POINTER(c_uint8), c_size_t)
    ENCRYPT_SUCCESS_CB = ctypes.WINFUNCTYPE(None, c_void_p, POINTER(c_uint8), c_size_t, POINTER(c_uint8))
    ERROR_CB = ctypes.WINFUNCTYPE(None, c_void_p, c_uint32)
else:
    DECRYPT_SUCCESS_CB = ctypes.PYFUNCTYPE(None, c_void_p, POINTER(c_uint8), c_size_t)
    ENCRYPT_SUCCESS_CB = ctypes.PYFUNCTYPE(None, c_void_p, POINTER(c_uint8), c_size_t, POINTER(c_uint8))
    ERROR_CB = ctypes.PYFUNCTYPE(None, c_void_p, c_uint32)

_lib.SC_EncryptAsync.argtypes = [c_void_p, POINTER(c_uint8), c_size_t, POINTER(c_uint8), c_size_t, ENCRYPT_SUCCESS_CB, ERROR_CB, c_void_p]
_lib.SC_EncryptAsync.restype = c_uint32
_lib.SC_DecryptAsync.argtypes = [c_void_p, POINTER(c_uint8), c_size_t, POINTER(c_uint8), c_size_t, DECRYPT_SUCCESS_CB, ERROR_CB, c_void_p]
_lib.SC_DecryptAsync.restype = c_uint32

# Keep global references to async callbacks to prevent GC
global_async_callbacks = []
global_async_userdata = []  # Keep user_data pointers alive

class SecureSession:
    def __init__(self):
        self._handle = _lib.SC_CreateSession()
        if not self._handle:
            raise SecureCommError(-1, "Failed to create session")

    def __del__(self):
        if hasattr(self, '_handle') and self._handle:
            _lib.SC_DestroySession(self._handle)
            self._handle = None

    def get_public_key(self):
        key_ptr = c_void_p()
        key_len = c_size_t()
        _check(_lib.SC_GetPublicKey(self._handle, byref(key_ptr), byref(key_len)), "GetPublicKey failed")
        try:
            buf = ctypes.string_at(key_ptr, key_len.value)
        finally:
            _lib.SC_FreeBytes(key_ptr)
        return buf

    def compute_shared_secret(self, peer_key: bytes):
        arr = (c_uint8 * len(peer_key)).from_buffer_copy(peer_key)
        _check(_lib.SC_ComputeSharedSecret(self._handle, arr, len(peer_key)), "ComputeSharedSecret failed")

    def encrypt(self, plaintext: bytes):
        data = (c_uint8 * len(plaintext)).from_buffer_copy(plaintext)
        ciphertext_ptr = c_void_p()
        ciphertext_len = c_size_t()
        nonce = (c_uint8 * 12)()
        _check(_lib.SC_Encrypt(self._handle, data, len(plaintext), byref(ciphertext_ptr), byref(ciphertext_len), nonce, 12), "Encrypt failed")
        try:
            ciphertext = ctypes.string_at(ciphertext_ptr, ciphertext_len.value)
            nonce_bytes = bytes(nonce)
        finally:
            _lib.SC_FreeBytes(ciphertext_ptr)
        return ciphertext, nonce_bytes

    def decrypt(self, ciphertext: bytes, nonce: bytes):
        ct = (c_uint8 * len(ciphertext)).from_buffer_copy(ciphertext)
        n = (c_uint8 * len(nonce)).from_buffer_copy(nonce)
        plaintext_ptr = c_void_p()
        plaintext_len = c_size_t()
        _check(_lib.SC_Decrypt(self._handle, ct, len(ciphertext), n, len(nonce), byref(plaintext_ptr), byref(plaintext_len)), "Decrypt failed")
        try:
            plaintext = ctypes.string_at(plaintext_ptr, plaintext_len.value)
        finally:
            _lib.SC_FreeBytes(plaintext_ptr)
        return plaintext

    def encrypt_async(self, plaintext: bytes, nonce: bytes, on_success, on_error):
        data = (c_uint8 * len(plaintext)).from_buffer_copy(plaintext)
        n = (c_uint8 * len(nonce)).from_buffer_copy(nonce)
        user_data = ctypes.py_object(on_success)
        user_data_err = ctypes.py_object(on_error)
        # Bridge: call Python callback from C
        def success_cb(user_data_ptr, encrypted_ptr, encrypted_len, nonce_ptr):
            encrypted = ctypes.string_at(encrypted_ptr, encrypted_len)
            nonce_val = bytes((ctypes.c_uint8 * 12).from_address(ctypes.addressof(nonce_ptr.contents)))
            cb = ctypes.cast(user_data_ptr, ctypes.py_object).value
            cb(encrypted, nonce_val)
        def error_cb(user_data_ptr, error_code):
            cb = ctypes.cast(user_data_ptr, ctypes.py_object).value
            cb(error_code)
        # Keep references alive
        self._last_success_cb = ENCRYPT_SUCCESS_CB(success_cb)
        self._last_error_cb = ERROR_CB(error_cb)
        global_async_callbacks.append(self._last_success_cb)
        global_async_callbacks.append(self._last_error_cb)
        _check(_lib.SC_EncryptAsync(self._handle, data, len(plaintext), n, len(nonce), self._last_success_cb, self._last_error_cb, ctypes.cast(ctypes.pointer(user_data), c_void_p)), "EncryptAsync failed")

    def decrypt_async(self, ciphertext: bytes, nonce: bytes, on_success, on_error):
        ct = (c_uint8 * len(ciphertext)).from_buffer_copy(ciphertext)
        n = (c_uint8 * len(nonce)).from_buffer_copy(nonce)
        ptr = ctypes.pointer(ctypes.py_object(on_success))
        global_async_userdata.append(ptr)  # Prevent GC of the pointer
        def success_cb(user_data_ptr, decrypted_ptr, decrypted_len):
            import ctypes
            PyGILState_Ensure = ctypes.pythonapi.PyGILState_Ensure
            PyGILState_Ensure.restype = ctypes.c_void_p
            PyGILState_Release = ctypes.pythonapi.PyGILState_Release
            PyGILState_Release.argtypes = [ctypes.c_void_p]
            gil_state = PyGILState_Ensure()
            try:
                print("[PY ASYNC] Entered success_cb (with GIL)")
                decrypted = ctypes.string_at(decrypted_ptr, decrypted_len)
                print(f"[PY ASYNC] Decrypted value: {repr(decrypted)}")
                cb = ctypes.cast(user_data_ptr, ctypes.py_object).value
                cb(decrypted)
                print("[PY ASYNC] success_cb: returned cleanly")
            except Exception as e:
                print("[PY ASYNC] Exception in success_cb (ffi):")
                import traceback; traceback.print_exc()
            finally:
                PyGILState_Release(gil_state)
                sys.stdout.flush()
        def error_cb(user_data_ptr, error_code):
            cb = ctypes.cast(user_data_ptr, ctypes.py_object).value
            cb(error_code)
        self._last_success_cb = DECRYPT_SUCCESS_CB(success_cb)
        self._last_error_cb = ERROR_CB(error_cb)
        global_async_callbacks.append(self._last_success_cb)
        global_async_callbacks.append(self._last_error_cb)
        _check(_lib.SC_DecryptAsync(self._handle, ct, len(ciphertext), n, len(nonce), self._last_success_cb, self._last_error_cb, ctypes.cast(ptr, c_void_p)), "DecryptAsync failed")

def initialize():
    _check(_lib.SC_Initialize(), "Library initialization failed")

def deinitialize():
    _check(_lib.SC_Deinitialize(), "Library deinitialization failed")

def get_version():
    return _lib.SC_GetVersion()
