use std::env::home_dir;
use redgold_schema::{from_hex, RgResult, SafeOption, error_info};
use redgold_schema::errors::into_error::ToErrorInfo;
use redgold_schema::structs::{Address, CurrencyAmount, SupportedCurrency};
use std::str::FromStr;
use std::time::Duration;

#[derive(Debug)]
pub struct MoneroMultisigTxInfo {
    pub num_transactions: u32,
    pub total_amount: f64,
    pub fee: f64,
    pub sending_amount: f64,
    pub recipient_address: String,
    pub change_amount: f64,
    pub change_address: String,
    pub ring_size: u32,
    pub has_payment_id: bool,
    pub is_payment_id_encrypted: bool,
}

use crate::{monero::wallet_cli::monero_wallet_cli::MoneroWalletCli, TestConstants};
use crate::util::mnemonic_support::MnemonicSupport;
use uuid::Uuid;
use redgold_common_no_wasm::readers_writers::FileUtils;
use redgold_common_no_wasm::cleanup::Cleanup;

impl MoneroWalletCli {
    pub async fn transfer_create(&mut self, dest: &str, amount: f64) -> RgResult<String> {
        let cmd = format!("transfer {} {}", dest, amount);
        self.write(cmd).await?;
        
        // Try multiple times to read the confirmation prompt
        let mut attempts = 0;
        let max_attempts = 5;
        
        while attempts < max_attempts {
            let output = self.try_read_extended(10).await?;
            
            // Check if we received the confirmation prompt
            if output.contains("Is this okay?  (Y/Yes/N/No):") {
                // Found the prompt, proceed with confirmation
                self.write("Yes").await?;
                
                // Wait for the transaction to be written to file
                let response = self.try_read_extended(15).await?;
                if response.contains("Unsigned transaction(s) successfully written to file:") {
                    let txset = "multisig_monero_tx".read_bytes().await?;
                    return Ok(hex::encode(txset));
                } else {
                    return Err(error_info(format!("Expected transaction success message but got: {}", response)));
                }
            } else if output.contains("Error") || output.contains("failed") {
                // If we got an error message, fail immediately
                return Err(error_info(format!("Transfer creation failed: {}", output)));
            }
            
            // Wait before trying again
            tokio::time::sleep(Duration::from_secs(2)).await;
            attempts += 1;
        }
        
        // If we reached here, we never got the confirmation prompt
        Err(error_info(format!("Failed to get confirmation prompt after {} attempts", max_attempts)))
    }

    pub async fn sign_multisig(&mut self, unsigned_tx_set_hex_encoded: impl AsRef<str>) -> RgResult<String> {
        "multisig_monero_tx".write_bytes(from_hex(unsigned_tx_set_hex_encoded.as_ref().to_string())?).await?;
        let cmd = format!("sign_multisig {}", "multisig_monero_tx");
        self.write(cmd).await?;
        self.try_read_expect("Is this okay?  (Y/Yes/N/No):").await?;
        self.write("Yes").await?;
        self.try_read_expect("successfully signed to file").await?;
        let txset = "multisig_monero_tx".read_bytes().await?;
        Ok(hex::encode(txset))
    }

    pub async fn submit_multisig(&mut self, tx_contents: impl AsRef<str>, submit: bool) -> RgResult<(MoneroMultisigTxInfo, Option<String>)> {
        "multisig_monero_tx".write_bytes(from_hex(tx_contents.as_ref().to_string())?).await?;
        let cmd = format!("submit_multisig {}", "multisig_monero_tx");
        self.write(cmd).await?;
        
        let response = self.try_read().await?;
        let tx_info = self.parse_multisig_tx_info(&response)?;
        
        self.write(if submit { "Yes" } else { "No" }).await?;
        
        let txid = if submit {
            self.try_read_expect("Transaction successfully submitted, transaction").await?;
            let txid = self.try_read().await?
                .split("transaction <").last().ok_msg("split")?
                .split(">").next().ok_msg("split")?
                .to_string();
            Some(txid)
        } else {
            None
        };
        
        "multisig_monero_tx".delete_file().await?;
        Ok((tx_info, txid))
    }

    fn parse_multisig_tx_info(&self, response: &str) -> RgResult<MoneroMultisigTxInfo> {
        // Find the transaction information section
        // It starts with something like "Loaded 1 transactions"
        let tx_info_start = response.find("Loaded ")
            .ok_msg("Could not find transaction info in response")?;
        
        // Extract the transaction info part (from "Loaded" until "Is this okay?")
        let tx_info_end = response[tx_info_start..].find(". Is this okay?")
            .map(|pos| tx_info_start + pos)
            .unwrap_or(response.len());
        
        let tx_info = &response[tx_info_start..tx_info_end];
        
        // Split by commas
        let parts: Vec<&str> = tx_info.split(", ").collect();
        
        // Parse tx count
        let tx_part = parts.get(0).ok_msg("missing tx part")?;
        let num_tx_str = tx_part.split_whitespace()
            .nth(1) // "Loaded 1 transactions" -> get "1"
            .ok_msg("missing tx count")?;
        
        let num_tx = num_tx_str.parse::<u32>()
            .map_err(|e| error_info(format!("Failed to parse tx count '{}': {}", num_tx_str, e)))?;
        
        // Parse total amount
        let total_part = parts.get(1).ok_msg("missing total part")?;
        let total = total_part.trim_start_matches("for ")
            .parse::<f64>()
            .map_err(|e| error_info(format!("Failed to parse total amount: {}", e)))?;
        
        // Parse fee
        let fee_part = parts.get(2).ok_msg("missing fee part")?;
        let fee = fee_part.trim_start_matches("fee ")
            .parse::<f64>()
            .map_err(|e| error_info(format!("Failed to parse fee: {}", e)))?;
        
        // Parse sending amount and recipient address
        let sending_part = parts.get(3).ok_msg("missing sending part")?;
        let sending_split: Vec<&str> = sending_part.split(" to ").collect();
        
        let sending = sending_split.get(0)
            .ok_msg("missing sending amount")?
            .trim_start_matches("sending ")
            .parse::<f64>()
            .map_err(|e| error_info(format!("Failed to parse sending amount: {}", e)))?;
        
        let recipient = sending_split.get(1)
            .ok_msg("missing recipient address")?
            .to_string();
        
        // Parse change amount and address
        let change_part = parts.get(4).ok_msg("missing change part")?;
        let change_split: Vec<&str> = change_part.split(" change to ").collect();
        
        let change = change_split.get(0)
            .ok_msg("missing change amount")?
            .parse::<f64>()
            .map_err(|e| error_info(format!("Failed to parse change amount: {}", e)))?;
        
        let change_addr = change_split.get(1)
            .ok_msg("missing change address")?
            .to_string();
        
        // Parse ring size
        let ring_part = parts.get(5).ok_msg("missing ring size part")?;
        let ring_size = ring_part.trim_start_matches("with min ring size ")
            .parse::<u32>()
            .map_err(|e| error_info(format!("Failed to parse ring size: {}", e)))?;
        
        // Parse payment ID info
        let payment_part = parts.get(6).ok_msg("missing payment ID part")?;
        let has_payment_id = !payment_part.contains("no payment ID");
        let is_encrypted = payment_part.contains("encrypted");
        
        Ok(MoneroMultisigTxInfo {
            num_transactions: num_tx,
            total_amount: total,
            fee,
            sending_amount: sending,
            recipient_address: recipient,
            change_amount: change,
            change_address: change_addr,
            ring_size,
            has_payment_id,
            is_payment_id_encrypted: is_encrypted,
        })
    }

    pub async fn export_multisig_info(&mut self, filename: Option<String>) -> RgResult<String> {
        let output_file = filename.unwrap_or_else(|| format!("multisig_info_{}", Uuid::new_v4().to_string()));
        let cmd = format!("export_multisig_info {}", output_file);
        self.write(cmd).await?;
        self.try_read_expect("Multisig info exported to").await?;
        
        let contents = output_file.read_bytes().await?;
        Ok(hex::encode(contents))
    }

    pub async fn import_multisig_info(&mut self, info_contents: Vec<String>) -> RgResult<()> {
        let tmp_files: Vec<String> = info_contents.iter()
        .map(|_| format!("multisig_info_{}", Uuid::new_v4().to_string())).collect();
        
        // Create cleanup handlers for all temporary files
        let _cleanups: Vec<_> = tmp_files.iter()
            .map(|f| Cleanup(f.clone()))
            .collect();
        
        // Write contents to temporary files
        for (content, tmp_file) in info_contents.iter().zip(tmp_files.iter()) {
            // tmp_file.write_string(content).await?;
            tmp_file.write_bytes(from_hex(content.clone())?).await?;
        }
        
        // Import all files
        let cmd = format!("import_multisig_info {}", tmp_files.join(" "));
        self.write(cmd).await?;
        
        // Try multiple times if needed
        let mut attempts = 0;
        while attempts < 3 {
            // Use extended timeout for better chance of catching the response
            let output = self.try_read_extended(30).await?;
            if output.contains("Multisig info imported") {
                return Ok(());
            }
            
            if output.contains("Height") && !output.contains("failed") {
                // Still syncing, wait a bit longer
                println!("Wallet still syncing during import, waiting before checking again...");
                tokio::time::sleep(Duration::from_secs(5)).await;
                attempts += 1;
                continue;
            }
            
            return Err(error_info(format!("Expected Multisig info imported but got {}", output)));
        }
        
        Err(error_info("Failed to import multisig info after multiple attempts"))
    }

    pub async fn verify_txset(
        &mut self, 
        tx_contents: impl AsRef<str>, 
        expected_dest: &Address, 
        expected_amount: &CurrencyAmount
    ) -> RgResult<()> {
        // Make sure we're synced first
        self.wait_sync().await?;
        
        // Try to verify the transaction set
        let result = self.submit_multisig(tx_contents, false).await;
        
        match result {
            Ok((tx_info, _)) => {
                // Convert expected address to string format for comparison
                let expected_addr_str = expected_dest.render_string()?;
                
                // Verify recipient address
                if tx_info.recipient_address != expected_addr_str {
                    return Err(error_info(format!("Destination address mismatch. Expected: {}, Got: {}", 
                        expected_addr_str, tx_info.recipient_address)));
                }
                
                // Verify amount (with some tolerance for floating point comparison)
                let expected_amount_f64 = expected_amount.to_fractional();
                let epsilon = 0.0000001; // Small tolerance for floating point comparison
                if (tx_info.sending_amount - expected_amount_f64).abs() > epsilon {
                    return Err(error_info(format!("Amount mismatch. Expected: {}, Got: {}", 
                        expected_amount_f64, tx_info.sending_amount)));
                }
                
                Ok(())
            }
            Err(e) => {
                // If the error appears to be synchronization-related, provide a clearer message
                if e.message.contains("Height") || e.message.contains("sync") {
                    return Err(error_info(format!("Wallet not fully synchronized for transaction verification: {}", e.message)));
                }
                Err(e)
            }
        }
    }
}

#[tokio::test]
async fn test_multisig_transfer() {
    if std::env::var("REDGOLD_DEBUG_DEVELOPER").is_err() {
        return;
    }

    println!("Starting multisig transfer test...");
    let dest_str = "46AYBkASoYPENtzG1A6fpVQooVkxoXJokJuz1MZzMzVK4XfhULjDEVB8UGpfHhFpgXBkBbUeRdKEZJArLJqR3ZF3UNyJYFr";
    let dest = Address::from_monero_external(dest_str);
    let dest_amount = CurrencyAmount::from_fractional_cur(0.001, SupportedCurrency::Monero).unwrap();

    let ci1 = TestConstants::test_words_pass().unwrap();
    let mut words = vec![ci1.clone()];
    for i in 1..3 {
        let ci = ci1.hash_derive_words(&i.to_string()).unwrap();
        words.push(ci);
    }
    let addr = "http://server:18081";

    // Open all five multisig wallets
    println!("Opening multisig wallets...");
    let mut clis = Vec::new();
    for (i, _) in words.iter().enumerate() {
        let path = home_dir().unwrap().join(format!("test_wallet_2of3_{}", i));
        println!("Opening wallet {} at path {:?}", i, path);
        
        let mut cli = MoneroWalletCli::open_existing_wallet(
                addr,
                path.to_str().unwrap(),
                None::<String>
        ).await.unwrap();
        clis.push(cli);
    }

    // Ensure all wallets are fully synced
    println!("Syncing all wallets...");
    for (i, cli) in clis.iter_mut().enumerate() {
        println!("Syncing wallet {}...", i);
        match cli.wait_sync().await {
            Ok(_) => println!("Wallet {} synced successfully", i),
            Err(e) => {
                println!("Warning: Wallet {} sync failed: {}", i, e.message);
                // Continue anyway, as the wallet might still work
            }
        }
    }

    // First, synchronize multisig info between all participants
    println!("Synchronizing multisig info between participants...");
    let mut export_files = Vec::new();
    
    // Each wallet exports their multisig info
    for (i, cli) in clis.iter_mut().enumerate() {
        match cli.export_multisig_info(None).await {
            Ok(export_info) => {
                export_files.push(export_info);
                println!("Wallet {} exported multisig info successfully", i + 1);
            },
            Err(e) => {
                println!("Error exporting multisig info from wallet {}: {}", i + 1, e.message);
                panic!("Failed to export multisig info from wallet {}", i + 1);
            }
        }
    
    }

    // Each wallet imports everyone else's multisig info
    for (i, cli) in clis.iter_mut().enumerate() {
        
        let other_exports: Vec<String> = export_files.iter().enumerate()
            .filter(|(j, _)| *j != i)  // Don't import your own export
            .map(|(_, export)| export.clone())
            .collect();
        
        match cli.import_multisig_info(other_exports).await {
            Ok(_) => println!("Wallet {} imported info from other wallets successfully", i + 1),
            Err(e) => {
                println!("Error importing multisig info to wallet {}: {}", i + 1, e.message);
                panic!("Failed to import multisig info to wallet {}", i + 1);
            }
        }
        
        // Increase delay between imports to avoid potential race conditions
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
    }

    // Now create and sign the transaction
    println!("\nCreating and signing transaction...");
    // Try to create the transaction with retries
    println!("Creating unsigned transaction...");
    let mut unsigned_txset = None;
    let mut attempts = 0;
    let max_attempts = 3;
    
    while attempts < max_attempts && unsigned_txset.is_none() {
        match clis[0].transfer_create(dest_str, dest_amount.to_fractional()).await {
            Ok(txset) => {
                println!("Created unsigned transaction set: {}", txset);
                unsigned_txset = Some(txset);
            },
            Err(e) => {
                println!("Failed to create transaction on attempt {}: {}", attempts + 1, e.message);
                tokio::time::sleep(Duration::from_secs(3)).await;
                attempts += 1;
            }
        }
    }
    
    let unsigned_txset = unsigned_txset.expect("Failed to create unsigned transaction after multiple attempts");
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

    // Get signatures from first three wallets (3-of-5 required)
    let mut current_txset = unsigned_txset;
    for i in 0..1 {
    

        clis[i+1].wait_sync().await.unwrap();
        // Verify the transaction before signing
        match clis[i + 1].verify_txset(&current_txset, &dest, &dest_amount).await {
            Ok(_) => println!("Wallet {} verified transaction contents successfully", i + 2),
            Err(e) => {
                println!("Error verifying transaction with wallet {}: {}", i + 2, e.message);
                panic!("Failed to verify transaction with wallet {}", i + 2);
            }
        }
        
        tokio::time::sleep(Duration::from_secs(2)).await;
        
        // Now sign the transaction
        match clis[i + 1].sign_multisig(&current_txset).await {
            Ok(signed_txset) => {
                println!("Wallet {} signed transaction set: {}", i + 2, signed_txset);
                current_txset = signed_txset;  // Use this signed txset for the next signer
            },
            Err(e) => {
                println!("Error signing transaction with wallet {}: {}", i + 2, e.message);
                panic!("Failed to sign transaction with wallet {}", i + 2);
            }
        }
        
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
    }

    
    // Submit the fully signed transaction (now has 3 of 5 signatures)
    match clis[0].submit_multisig(&current_txset, true).await {
        Ok((tx_info, txid)) => {
            println!("Transaction information: {:?}", tx_info);
            println!("Transaction submitted with ID: {}", txid.unwrap_or_else(|| "No TXID returned".to_string()));
        },
        Err(e) => {
            println!("Error submitting transaction: {}", e.message);
            panic!("Failed to submit transaction");
        }
    }
    
    println!("Multisig transfer test completed successfully");
}
