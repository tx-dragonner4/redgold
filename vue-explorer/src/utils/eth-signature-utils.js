import { ethers } from 'ethers';

export function recoverPublicKeyFromSignature(message, signature) {
  try {
    // Remove "0x" prefix if present
    const cleanSignature = signature.startsWith('0x') ? signature : '0x' + signature;
    
    // Hash the message using Ethereum's personal_sign format
    const messageHash = ethers.utils.hashMessage(message);
    
    // Recover the public key
    const publicKey = ethers.utils.recoverPublicKey(messageHash, cleanSignature);
    
    // Convert the public key to bytes using arrayify
    const publicKeyBytes = ethers.utils.arrayify(publicKey);
    
    return {
      publicKeyBytes,
      error: null
    };
  } catch (error) {
    return {
      publicKeyBytes: null,
      error: error.message
    };
  }
}
