use redgold_common_no_wasm::cmd::run_cmd_safe;
use redgold_schema::util::times::current_time_millis;
use redgold_schema::{structs, RgResult};
use sequoia_openpgp::packet::key::{Key4, PrimaryRole, SecretParts, SecretKeyMaterial};
use sequoia_openpgp::packet::prelude::SignatureBuilder;
use sequoia_openpgp::packet::UserID;
use sequoia_openpgp::serialize::{Marshal, Serialize};
use sequoia_openpgp::armor::{Kind, Writer};
use sequoia_openpgp::types::{Features, HashAlgorithm, KeyFlags, SignatureType, SymmetricAlgorithm};
use sequoia_openpgp::{Cert, Packet};
use sequoia_openpgp::cert;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sequoia_openpgp::parse::Parse;
use crate::TestConstants;

fn system_time_from_millis(millis: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(millis)
}

/// Derive entropy for a specific purpose by hashing the master entropy with a label
fn derive_entropy_bytes(entropy: &[u8; 32], label: impl Into<String>) -> [u8; 32] {
    let mut derived_entropy = entropy.to_vec();
    derived_entropy.extend(label.into().as_bytes());
    let ed25519_entropy = structs::Hash::digest(derived_entropy).raw_bytes().unwrap();
    let mut array = [0u8; 32];
    array.copy_from_slice(&ed25519_entropy);
    array
}

/// Helper function to create a subkey binding signature
fn create_subkey_binding_sig(
    creation_time: SystemTime,
    flags: KeyFlags,
) -> SignatureBuilder {
    SignatureBuilder::new(SignatureType::SubkeyBinding)
        .set_hash_algo(HashAlgorithm::SHA512)
        .set_signature_creation_time(creation_time).expect("signature creation time")
        .set_features(Features::sequoia()).expect("features")
        .set_key_flags(flags).expect("key flags")
}

pub fn gpg_from_entropy(
    ed25519_entropy: &[u8; 32],
    user_name: Option<String>,
    email: Option<String>,
    time: Option<u64>
) -> RgResult<(Vec<u8>, String)> {

    let current_time = time.unwrap_or(current_time_millis() as u64);
    let creation_time = system_time_from_millis(current_time);

    // Create primary key for certification and signing
    // Ensure we're creating a key with unencrypted secret key material
    let secret_key = Key4::import_secret_ed25519(ed25519_entropy, creation_time)
        .expect("import secret ed25519");
    
    // Verify that the key has secret key material
    assert!(matches!(secret_key.optional_secret(), Some(SecretKeyMaterial::Unencrypted(_))),
            "Primary key should have unencrypted secret key material");
    
    // Format user ID
    let uid = if let Some(email) = email {
        format!("{} <{}>", user_name.unwrap_or_default(), email)
    } else {
        user_name.unwrap_or_default()
    };

    // Define key flags for different purposes
    let primary_flags = KeyFlags::empty()
        .set_certification()
        .set_signing();

    let auth_flags = KeyFlags::empty()
        .set_authentication();

    let storage_enc_flags = KeyFlags::empty()
        .set_storage_encryption();

    let transport_enc_flags = KeyFlags::empty()
        .set_transport_encryption();

    // Create primary key signature
    let sig = sig_builder(creation_time, &primary_flags);

    // Create signer from primary key
    let mut signer = secret_key.clone().into_keypair()
        .expect("key generated above has a secret");

    // Create the certificate with the primary key
    // Ensure we're using SecretKey with unencrypted secret key material
    let primary_key_packet = Packet::SecretKey(secret_key.into());
    let cert = Cert::try_from(vec![
        primary_key_packet
    ]).expect("creating cert from secret key");
    
    // Sign the primary key
    let sig = sig.sign_direct_key(&mut signer, cert.primary_key().key()).expect("sign direct");

    // Initialize packet accumulator with primary key signature
    let mut acc = vec![
        Packet::from(sig),
    ];

    // Add user ID and bind it to the certificate
    let uid_sig = SignatureBuilder::new(SignatureType::PositiveCertification)
        .set_hash_algo(HashAlgorithm::SHA512)
        .set_signature_creation_time(creation_time).expect("signature creation time")
        .set_features(Features::sequoia()).expect("features")
        .set_key_flags(primary_flags.clone()).expect("key flags")
        .set_primary_userid(true).expect("primary userid");

    let user_id: UserID = uid.clone().into();
    let signature = user_id.bind(&mut signer, &cert, uid_sig).expect("bind");
    acc.push(user_id.into());
    acc.push(signature.into());

    // Add authentication subkey
    let auth_entropy = derive_entropy_bytes(ed25519_entropy, "authentication");
    let auth_key = Key4::import_secret_ed25519(&auth_entropy, creation_time)
        .expect("import secret ed25519 for auth key");
    
    // Verify that the auth key has secret key material
    assert!(matches!(auth_key.optional_secret(), Some(SecretKeyMaterial::Unencrypted(_))),
            "Auth key should have unencrypted secret key material");
    let auth_packet = Packet::SecretSubkey(auth_key.into());
    acc.push(auth_packet.clone());

    // Create binding signature for authentication subkey
    let auth_sig = create_subkey_binding_sig(creation_time, auth_flags);

    // Sign the authentication subkey
    // Extract the key from the auth_packet directly instead of trying to access it through the certificate
    let auth_key = match &auth_packet {
        Packet::SecretSubkey(key) => key.clone(),
        _ => panic!("Expected SecretSubkey packet"),
    };
    
    let auth_binding = auth_sig.sign_subkey_binding(
        &mut signer,
        cert.primary_key().key(),
        &auth_key
    ).expect("sign auth subkey");
    acc.push(auth_binding.into());

    // Add storage encryption subkey - using Curve25519 (X25519) for encryption
    let storage_enc_entropy = derive_entropy_bytes(ed25519_entropy, "storage_encryption");
    let storage_enc_key = Key4::import_secret_cv25519(
        &storage_enc_entropy,
        HashAlgorithm::SHA512,
        SymmetricAlgorithm::AES256,
        creation_time
    ).expect("import secret cv25519 for storage encryption key");
    
    // Verify that the storage encryption key has secret key material
    assert!(matches!(storage_enc_key.optional_secret(), Some(SecretKeyMaterial::Unencrypted(_))),
            "Storage encryption key should have unencrypted secret key material");
    let storage_enc_packet = Packet::SecretSubkey(storage_enc_key.into());
    acc.push(storage_enc_packet.clone());

    // Create binding signature for storage encryption subkey
    let storage_enc_sig = create_subkey_binding_sig(creation_time, storage_enc_flags);

    // Sign the storage encryption subkey
    // Extract the key from the storage_enc_packet directly
    let storage_enc_key_packet = match &storage_enc_packet {
        Packet::SecretSubkey(key) => key.clone(),
        _ => panic!("Expected SecretSubkey packet"),
    };
    
    let storage_enc_binding = storage_enc_sig.sign_subkey_binding(
        &mut signer,
        cert.primary_key().key(),
        &storage_enc_key_packet
    ).expect("sign storage encryption subkey");
    acc.push(storage_enc_binding.into());

    // Add transport encryption subkey - using Curve25519 (X25519) for encryption
    let transport_enc_entropy = derive_entropy_bytes(ed25519_entropy, "transport_encryption");
    let transport_enc_key = Key4::import_secret_cv25519(
        &transport_enc_entropy,
        HashAlgorithm::SHA512,
        SymmetricAlgorithm::AES256,
        creation_time
    ).expect("import secret cv25519 for transport encryption key");
    
    // Verify that the transport encryption key has secret key material
    assert!(matches!(transport_enc_key.optional_secret(), Some(SecretKeyMaterial::Unencrypted(_))),
            "Transport encryption key should have unencrypted secret key material");
    let transport_enc_packet = Packet::SecretSubkey(transport_enc_key.into());
    acc.push(transport_enc_packet.clone());

    // Create binding signature for transport encryption subkey
    let transport_enc_sig = create_subkey_binding_sig(creation_time, transport_enc_flags);

    // Sign the transport encryption subkey
    // Extract the key from the transport_enc_packet directly
    let transport_enc_key_packet = match &transport_enc_packet {
        Packet::SecretSubkey(key) => key.clone(),
        _ => panic!("Expected SecretSubkey packet"),
    };
    
    let transport_enc_binding = transport_enc_sig.sign_subkey_binding(
        &mut signer,
        cert.primary_key().key(),
        &transport_enc_key_packet
    ).expect("sign transport encryption subkey");
    acc.push(transport_enc_binding.into());

    // Finalize the certificate with all components
    let cert = cert.insert_packets(acc).expect("insert packets");
    
    // Convert the Cert to a Tsk (Transferable Secret Key) to ensure secret key material is included
    let tsk = cert.into_tsk();
    
    // Export for GPG in binary format - ensure we're serializing with secret key material
    let mut out = Vec::new();
    // Use Serialize trait to serialize the TSK with secret key material
    sequoia_openpgp::serialize::Serialize::serialize(&tsk, &mut out).expect("serialize binary");
    
    // Export for GPG in ASCII-armored format (text format for import)
    let mut armored_out = Vec::new();
    {
        let mut writer = Writer::new(&mut armored_out, Kind::SecretKey)
            .expect("create armor writer");
        // Use Serialize trait to serialize the TSK with secret key material
        sequoia_openpgp::serialize::Serialize::serialize(&tsk, &mut writer).expect("serialize armor");
        writer.finalize().expect("finalize armor");
    }
    let cert_dump = String::from_utf8(armored_out).expect("valid UTF-8");
    
    Ok((out, cert_dump))
}

fn sig_builder(creation_time: SystemTime, flags: &KeyFlags) -> SignatureBuilder {
    SignatureBuilder::new(SignatureType::DirectKey)
        // GnuPG wants at least a 512-bit hash for P521 keys.
        .set_hash_algo(HashAlgorithm::SHA512)
        .set_signature_creation_time(creation_time).expect("signature creation time")
        .set_features(Features::sequoia()).expect("signature creation time")
        .set_key_flags(flags.clone()).expect("signature set_key_flags time")
        .set_key_validity_period(None).expect("signature set_key_validity_period time")
        .set_preferred_hash_algorithms(vec![
            HashAlgorithm::SHA512,
            HashAlgorithm::SHA256,
        ]).expect("signature set_preferred_hash_algorithms time")
        .set_preferred_symmetric_algorithms(vec![
            SymmetricAlgorithm::AES256,
            SymmetricAlgorithm::AES128,
        ]).expect("signature set_preferred_symmetric_algorithms time")
}

use sequoia_openpgp::cert::CertBuilder;
use crate::solana::derive_solana::SolanaWordPassExt;

#[test]
pub fn gpg_test() {
    use std::fs::File;
    use std::io::{Read, Write};

    let tc = TestConstants::new();
    let sk = tc.words_pass.derive_solana_keys().unwrap();
    // In ed25519-dalek 2.1.1, we use to_bytes() instead of to_scalar_bytes()
    let entropy = sk.0.to_bytes();
    // let entropy = tc.secret.secret_bytes();
    let user_name = "test".to_string();
    let email = Some("test@test.com".to_string());
    let (out, vert) = gpg_from_entropy(&entropy, Some(user_name), email, None).expect("gpg_from_entropy");
    println!("out: {}", hex::encode(out.clone()));
    println!("out: {}", vert);
    
    // // Write the key to a file for testing
    // let output_file = "test-key.asc";
    // let mut file = File::create(output_file).expect("Failed to create test-key.asc file");
    // file.write_all(vert.as_bytes()).expect("Failed to write to test-key.asc file");
    // println!("GPG key written to {}", output_file);

    // let (stdout, stderr) = run_cmd_safe("gpg", vec!["--list-packets", output_file]).expect("Failed to run gpg --list-packets");
    // println!("stdout: {}", stdout);
    // println!("stderr: {}", stderr);

    // assert!(stdout.contains(":secret"));
    // // this works
    
    // // Also write the binary format to a file for testing with gpg --list-packets
    // let binary_file = "test-key.gpg";
    // let mut bin_file = File::create(binary_file).expect("Failed to create test-key.gpg file");
    // bin_file.write_all(&out).expect("Failed to write to test-key.gpg file");
    // println!("GPG binary key written to {}", binary_file);
    
    // // Import the key into GPG
    // let cmd = "gpg";
    // let args = vec!["--batch", "--yes", "--import", output_file];
    // let (stdout, stderr) = run_cmd_safe(cmd, args).expect("Failed to import key");
    
    // println!("GPG import output:");
    // println!("stdout: {}", stdout);
    // println!("stderr: {}", stderr);
    
    // // Extract the key ID from the import output
    // let key_id = if let Some(pos) = stderr.find("key ") {
    //     let start = pos + 4;
    //     let end = stderr[start..].find(':').map(|p| start + p).unwrap_or(stderr.len());
    //     stderr[start..end].trim().to_string()
    // } else {
    //     "AD7C02E5E9CAC1CA".to_string() // Fallback to hardcoded key ID
    // };
    
    // println!("Key ID: {}", key_id);
    
    // // Export the secret key to verify it was imported correctly
    // let cmd = "gpg";
    // let args = vec!["--batch", "--yes", "--export-secret-keys", &key_id];
    // let (stdout, stderr) = run_cmd_safe(cmd, args).expect("Failed to export secret key");
    
    // // If we can export the secret key, it means it was imported correctly with secret material
    // assert!(!stdout.is_empty(), "Failed to export secret key - no secret key material was imported");
    
    // println!("\nSecret key successfully exported, which confirms it was imported with secret material");
    
    // // Clean up - delete the imported key
    // let cmd = "gpg";
    // let args = vec!["--batch", "--yes", "--delete-secret-and-public-key", &key_id];
    // let _ = run_cmd_safe(cmd, args);
}
