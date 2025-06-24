using System;
using System.Runtime.InteropServices;

namespace SecureComm
{
    internal static class NativeMethods
    {
        private const string DllName = "secure_comm_capi.dll";

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern uint SC_Initialize();

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern uint SC_Deinitialize();

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern IntPtr SC_CreateSession();

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern uint SC_DestroySession(IntPtr session);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern uint SC_GetPublicKey(
            IntPtr session,
            out IntPtr publicKey,
            out UIntPtr publicKeyLen);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern uint SC_ComputeSharedSecret(
            IntPtr session,
            byte[] peerPublicKey,
            UIntPtr peerPublicKeyLen);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern uint SC_Encrypt(
            IntPtr session,
            byte[] data,
            UIntPtr dataLen,
            out IntPtr encrypted,
            out UIntPtr encryptedLen,
            byte[] nonce,
            UIntPtr nonceLen);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern uint SC_Decrypt(
            IntPtr session,
            byte[] encrypted,
            UIntPtr encryptedLen,
            byte[] nonce,
            UIntPtr nonceLen,
            out IntPtr decrypted,
            out UIntPtr decryptedLen);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        internal static extern uint SC_FreeBytes(IntPtr buffer);
    }
}
