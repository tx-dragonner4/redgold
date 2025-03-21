use ethers::core::types::Signature as EthSignature;
use ethers::utils::hash_message;
use hex::FromHex;
use k256::ecdsa::{RecoveryId, Signature as K256Signature, VerifyingKey};
use redgold_schema::{error_info, RgResult};

/// Recovers the public key from a MetaMask personal_sign signature
/// The message is prefixed with "\x19Ethereum Signed Message:\n" + message.length
pub fn recover_metamask_public_key(message: &str, signature: &str) -> RgResult<Vec<u8>> {
    // Remove "0x" prefix if present
    let signature = signature.trim_start_matches("0x");
    
    // Parse the signature
    let sig_bytes = Vec::from_hex(signature)
        .map_err(|e| error_info(&format!("Invalid signature hex: {}", e)))?;
    
    let signature = EthSignature::try_from(sig_bytes.as_slice())
        .map_err(|e| error_info(&format!("Invalid signature format: {}", e)))?;
    
    // Hash the message using Ethereum's personal_sign format
    let message_hash = hash_message(message);
    
    // Create signature components
    let mut sig_bytes = [0u8; 64];
    signature.r.to_big_endian(&mut sig_bytes[0..32]);
    signature.s.to_big_endian(&mut sig_bytes[32..64]);
    let recovery_id = RecoveryId::from_byte((signature.v - 27) as u8)
        .ok_or_else(|| error_info("Invalid recovery ID"))?;
    
    // Create signature
    let sig = K256Signature::try_from(&sig_bytes[..])
        .map_err(|e| error_info(&format!("Invalid signature format: {}", e)))?;
    
    // Recover public key
    let verifying_key = VerifyingKey::recover_from_prehash(
        message_hash.as_bytes(),
        &sig,
        recovery_id
    ).map_err(|e| error_info(&format!("Could not recover public key: {}", e)))?;
    
    // Convert to uncompressed public key bytes
    Ok(verifying_key.to_encoded_point(false).as_bytes().to_vec())
}

/// Verifies a MetaMask personal_sign signature against a public key
pub fn verify_metamask_signature(message: &str, signature: &str, expected_public_key: &str) -> RgResult<bool> {
    let recovered_key = recover_metamask_public_key(message, signature)?;
    let expected_bytes = hex::decode(expected_public_key.trim_start_matches("0x"))
        .map_err(|e| error_info(&format!("Invalid public key hex: {}", e)))?;
    Ok(recovered_key == expected_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recover_metamask_public_key() {
        let message = "Hello, MetaMask!";
        let signature = "0x90a938f7457df6e8f741264c32697fc52f9a8f867c52dd70713d9d2d472f2e415d9c94148991bbe1f4a1818d1dff09165782749c877f5cf1eff4ef126e55714d1c";
        
        let result = recover_metamask_public_key(message, signature);
        assert!(result.is_ok());
        let recovered_key = result.unwrap();
        
        // Verify it's an uncompressed public key (65 bytes starting with 0x04)
        assert_eq!(recovered_key.len(), 65);
        assert_eq!(recovered_key[0], 0x04);
    }

    #[test]
    fn test_verify_metamask_signature() {
        let message = "Hello, MetaMask!";
        let signature = "0x90a938f7457df6e8f741264c32697fc52f9a8f867c52dd70713d9d2d472f2e415d9c94148991bbe1f4a1818d1dff09165782749c877f5cf1eff4ef126e55714d1c";
        let recovered_key = recover_metamask_public_key(message, signature).unwrap();
        let public_key = hex::encode(&recovered_key);
        
        let result = verify_metamask_signature(message, signature, &format!("0x{}", public_key));
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_invalid_signature() {
        let message = "Hello, MetaMask!";
        let signature = "0x1234"; // Invalid signature
        
        let result = recover_metamask_public_key(message, signature);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_public_key() {
        let message = "Hello, MetaMask!";
        let signature = "0x90a938f7457df6e8f741264c32697fc52f9a8f867c52dd70713d9d2d472f2e415d9c94148991bbe1f4a1818d1dff09165782749c877f5cf1eff4ef126e55714d1c";
        let public_key = "0x1234"; // Invalid public key
        
        let result = verify_metamask_signature(message, signature, public_key);
        assert!(result.unwrap() == false);
    }
}
