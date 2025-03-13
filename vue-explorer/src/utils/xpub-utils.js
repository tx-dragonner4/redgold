/**
 * Utility functions for working with extended public keys (xpubs)
 */
import BIP32Factory from 'bip32';
import * as ecc from 'tiny-secp256k1';

// Initialize the BIP32 factory with the secp256k1 implementation
const bip32 = BIP32Factory(ecc);

/**
 * Derives a child public key from an xpub at a specific derivation path
 * 
 * @param {string} xpub - The extended public key in xpub format
 * @param {string} path - The derivation path (e.g. "0/0" or "m/0/0")
 * @returns {Object} - Object containing the derived public key bytes and error if any
 */
export function derivePublicKeyFromXpub(xpub, path) {
  try {
    // Normalize the path (remove 'm/' prefix if present)
    const normalizedPath = path.replace(/^m\//, '');
    
    // Parse the xpub
    const hdNode = bip32.fromBase58(xpub);
    
    // Split the path into its components
    const pathComponents = normalizedPath.split('/');
    
    // Derive the child key
    let derivedNode = hdNode;
    for (const component of pathComponents) {
      // Check if it's a hardened derivation (which isn't possible with xpubs)
      if (component.endsWith("'") || component.endsWith("h")) {
        throw new Error("Cannot perform hardened derivation with an xpub");
      }
      
      const index = parseInt(component, 10);
      if (isNaN(index)) {
        throw new Error(`Invalid path component: ${component}`);
      }
      
      derivedNode = derivedNode.derive(index);
    }
    
    // Get the public key in compressed format
    const publicKeyBytes = derivedNode.publicKey;
    
    return {
      publicKeyBytes: Array.from(publicKeyBytes),
      error: null
    };
  } catch (error) {
    return {
      publicKeyBytes: null,
      error: error.message
    };
  }
}
