using System;
using System.Runtime.InteropServices;

namespace SecureComm
{
    public enum SecureCommError : uint
    {
        Success = 0,
        InitializationError = 1,
        DeinitializationError = 2,
        SessionCreationError = 3,
        SessionFreeError = 4,
        KeyExchangeError = 5,
        EncryptionError = 6,
        DecryptionError = 7,
        IntegrityError = 8,
        InvalidInput = 9,
        MemoryAllocationError = 10,
        SessionNotInitialized = 11,
        RandomnessError = 12
    }

    public class SecureCommException : Exception
    {
        public SecureCommError ErrorCode { get; }
        public SecureCommException(SecureCommError code)
            : base($"SecureComm error: {code}")
        {
            ErrorCode = code;
        }
    }

    public static class SecureComm
    {
        public static void Initialize()
        {
            Check(NativeMethods.SC_Initialize());
        }

        public static void Deinitialize()
        {
            Check(NativeMethods.SC_Deinitialize());
        }

        internal static void Check(uint errorCode)
        {
            if (errorCode != 0)
                throw new SecureCommException((SecureCommError)errorCode);
        }
    }

    public class SecureSession : IDisposable
    {
        private IntPtr _handle;
        private bool _disposed;

        public SecureSession()
        {
            _handle = NativeMethods.SC_CreateSession();
            if (_handle == IntPtr.Zero)
                throw new SecureCommException(SecureCommError.SessionCreationError);
        }

        public byte[] GetPublicKey()
        {
            CheckDisposed();
            NativeMethods.SC_GetPublicKey(_handle, out var ptr, out var len);
            try
            {
                var length = (ulong)len;
                var managed = new byte[length];
                Marshal.Copy(ptr, managed, 0, (int)length);
                NativeMethods.SC_FreeBytes(ptr);
                return managed;
            }
            catch
            {
                if (ptr != IntPtr.Zero)
                    NativeMethods.SC_FreeBytes(ptr);
                throw;
            }
        }

        public void ComputeSharedSecret(byte[] peerKey)
        {
            CheckDisposed();
            if (peerKey == null || peerKey.Length != 32)
                throw new ArgumentException("peerKey must be 32 bytes");
            SecureComm.Check(NativeMethods.SC_ComputeSharedSecret(_handle, peerKey, (UIntPtr)peerKey.Length));
        }

        public (byte[] Ciphertext, byte[] Nonce) Encrypt(byte[] plaintext)
        {
            CheckDisposed();
            if (plaintext == null)
                throw new ArgumentNullException(nameof(plaintext));
            var nonce = new byte[12];
            NativeMethods.SC_Encrypt(_handle, plaintext, (UIntPtr)plaintext.Length, out var ptr, out var len, nonce, (UIntPtr)nonce.Length);
            try
            {
                var length = (ulong)len;
                var ciphertext = new byte[length];
                Marshal.Copy(ptr, ciphertext, 0, (int)length);
                NativeMethods.SC_FreeBytes(ptr);
                return (ciphertext, nonce);
            }
            catch
            {
                if (ptr != IntPtr.Zero)
                    NativeMethods.SC_FreeBytes(ptr);
                throw;
            }
        }

        public byte[] Decrypt(byte[] ciphertext, byte[] nonce)
        {
            CheckDisposed();
            if (ciphertext == null || nonce == null)
                throw new ArgumentNullException();
            NativeMethods.SC_Decrypt(_handle, ciphertext, (UIntPtr)ciphertext.Length, nonce, (UIntPtr)nonce.Length, out var ptr, out var len);
            try
            {
                var length = (ulong)len;
                var plaintext = new byte[length];
                Marshal.Copy(ptr, plaintext, 0, (int)length);
                NativeMethods.SC_FreeBytes(ptr);
                return plaintext;
            }
            catch
            {
                if (ptr != IntPtr.Zero)
                    NativeMethods.SC_FreeBytes(ptr);
                throw;
            }
        }

        public void Dispose()
        {
            if (!_disposed)
            {
                if (_handle != IntPtr.Zero)
                {
                    NativeMethods.SC_DestroySession(_handle);
                    _handle = IntPtr.Zero;
                }
                _disposed = true;
                GC.SuppressFinalize(this);
            }
        }

        ~SecureSession()
        {
            Dispose();
        }

        private void CheckDisposed()
        {
            if (_disposed)
                throw new ObjectDisposedException(nameof(SecureSession));
        }
    }
}
