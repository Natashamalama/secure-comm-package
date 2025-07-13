using System;
using SecureComm;

class Program
{
    static void Main()
    {
        SecureComm.SecureComm.Initialize();
        try
        {
            using var alice = new SecureSession();
            using var bob = new SecureSession();

            var alicePub = alice.GetPublicKey();
            var bobPub = bob.GetPublicKey();

            alice.ComputeSharedSecret(bobPub);
            bob.ComputeSharedSecret(alicePub);

            var message = System.Text.Encoding.UTF8.GetBytes("Hello, Bob!");
            var (ciphertext, nonce) = alice.Encrypt(message);

            var decrypted = bob.Decrypt(ciphertext, nonce);
            Console.WriteLine("Decrypted: " + System.Text.Encoding.UTF8.GetString(decrypted));
        }
        catch (SecureCommException ex)
        {
            Console.WriteLine("SecureComm error: " + ex.ErrorCode);
        }
        finally
        {
            SecureComm.SecureComm.Deinitialize();
        }
    }
}
