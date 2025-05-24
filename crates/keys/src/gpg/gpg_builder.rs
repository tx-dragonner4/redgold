use bon::Builder;
use redgold_schema::keys::words_pass::WordsPass;
use redgold_schema::{from_hex, RgResult, SafeOption};
use crate::solana::derive_solana::{generate_solana_keypair, SolanaWordPassExt};
use crate::util::mnemonic_support::MnemonicSupport;
use crate::gpg::gpg_generate::gpg_from_entropy;

/// Builder for generating GPG certificates from various sources
#[derive(Builder, Default)]
pub struct GpgBuilder {
    /// Optional entropy string (hex-encoded) to derive the GPG key from
    pub entropy: Option<String>,
    /// Optional user name for the GPG certificate
    pub user_name: Option<String>,
    /// Optional email for the GPG certificate
    pub email: Option<String>,
    /// Optional timestamp for reproducible key generation
    pub time: Option<i64>,
    /// Optional derivation path for deriving keys from mnemonic
    pub path: Option<String>,
    /// Optional password/passphrase for the mnemonic
    pub words_pass: Option<WordsPass>,
    /// Optional index for the derivation path
    pub index: Option<i64>,
}

impl GpgBuilder {
    /// Build the GPG certificate using the provided parameters
    pub fn generate(&self) -> RgResult<(Vec<u8>, String)> {

        // Get the entropy bytes
        let entropy_bytes = if let Some(entropy_hex) = &self.entropy {
            let mut array = [0u8; 32];
            array.copy_from_slice(&from_hex(entropy_hex.clone())?);
            array
        } else {

            // Default path if not provided
            let path = self.path.clone().unwrap_or_else(|| "m/44'/501'/0'/0'/0".to_string());
            
            // Default index if not provided
            let index = self.index.unwrap_or(0);
            
            // If path has a placeholder for index, replace it
            let final_path = format!("{}/{}", path, index);
        
            // Derive the seed at the specified path
            let wp = self.words_pass.as_ref().ok_msg("No words pass or entropy provided")?;
            let seed = wp.derive_seed_at_path(&final_path)?;
            let sk = generate_solana_keypair(seed);
            let entropy = sk.0.to_bytes();
            entropy
        };
        
        // Convert i64 time to u64 if provided
        let time_u64 = self.time.map(|t| t as u64);
        
        // Generate the GPG certificate
        gpg_from_entropy(
            &entropy_bytes,
            self.user_name.clone(),
            self.email.clone(),
            time_u64
        )
    }
    
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TestConstants;
    
    #[test]
    fn test_gpg_builder_with_solana_keypair() {
        // Get test constants
        let tc = TestConstants::new();
        
        // Derive Solana keys
        let solana_keys = tc.words_pass.derive_solana_keys().unwrap();
        let entropy = solana_keys.0.to_bytes();
        
        // Create builder with entropy from Solana keypair
        let builder = GpgBuilder::builder()
            .entropy(hex::encode(entropy))
            .user_name("Test User".to_string())
            .email("test@example.com".to_string())
            .build();
        // Build the GPG certificate
        let result = builder.generate().unwrap();
        
        // Verify the result
        assert!(!result.0.is_empty(), "Binary output should not be empty");
        assert!(result.1.contains("BEGIN PGP PRIVATE KEY BLOCK"), "ASCII armor should contain PGP header");
        assert!(result.1.contains("END PGP PRIVATE KEY BLOCK"), "ASCII armor should contain PGP footer");
        
        println!("Generated GPG key: {}", result.1);
    }
    
    #[test]
    fn test_gpg_builder_with_path_and_index() {
        let tc = TestConstants::new();
        // Create builder with path and index
        let builder = GpgBuilder::builder()
            .path("m/44'/501'/0'/0'".to_string())
            .index(1)
            .user_name("Path Test".to_string())
            .email("path@example.com".to_string())
            .words_pass(tc.words_pass)
            .build();
        
        // Build the GPG certificate
        let result = builder.generate().unwrap();
        
        // Verify the result
        assert!(!result.0.is_empty(), "Binary output should not be empty");
        assert!(result.1.contains("BEGIN PGP PRIVATE KEY BLOCK"), "ASCII armor should contain PGP header");
        assert!(result.1.contains("END PGP PRIVATE KEY BLOCK"), "ASCII armor should contain PGP footer");
        
        println!("Generated GPG key with path and index: {}", result.1);
    }
    
}
