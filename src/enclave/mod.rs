pub mod processor;

use crate::crypto::{EnclaveKeys, SealedData};
use anyhow::Result;
use chrono::{DateTime, Utc};
use ed25519_dalek::VerifyingKey;
use serde::{Deserialize, Serialize};

/// Represents a sealed (encrypted) bid
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SealedBid {
    pub bid_id: String,
    pub auction_id: String,
    pub sealed_data: SealedData,
    pub timestamp: DateTime<Utc>,
    /// Attestation signature from the enclave
    #[serde(with = "hex::serde")]
    pub attestation: [u8; 64],
}

/// Decrypted bid data (only visible inside enclave)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BidData {
    pub bidder_id: String,
    pub amount: u64,
    pub timestamp: DateTime<Utc>,
}

impl BidData {
    pub fn new(bidder_id: String, amount: u64) -> Self {
        BidData {
            bidder_id,
            amount,
            timestamp: Utc::now(),
        }
    }

    /// Serialize bid data for encryption
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(self)?)
    }

    /// Deserialize bid data from decrypted bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Ok(serde_json::from_slice(bytes)?)
    }
}

/// The simulated TEE enclave
pub struct Enclave {
    keys: EnclaveKeys,
}

impl Enclave {
    /// Create a new enclave with generated keys
    pub fn new() -> Self {
        Enclave {
            keys: EnclaveKeys::generate(),
        }
    }

    /// Create an enclave from existing keys
    pub fn from_keys(keys: EnclaveKeys) -> Self {
        Enclave { keys }
    }

    /// Get the enclave's keys for persistence
    pub fn keys(&self) -> &EnclaveKeys {
        &self.keys
    }

    /// Get the enclave's public verification key
    pub fn attestation_key(&self) -> VerifyingKey {
        self.keys.verification_key()
    }

    /// Seal a bid inside the enclave
    pub fn seal_bid(
        &self,
        auction_id: String,
        bidder_id: String,
        amount: u64,
    ) -> Result<SealedBid> {
        // Create bid data
        let bid_data = BidData::new(bidder_id, amount);
        let bid_bytes = bid_data.to_bytes()?;

        // Encrypt the bid
        let sealed_data = self.keys.encrypt(&bid_bytes)?;

        // Generate unique bid ID
        let bid_id = format!(
            "bid_{}",
            hex::encode(&sealed_data.nonce[..8])
        );

        // Create attestation signature
        let attestation_message = format!("{}:{}", auction_id, bid_id);
        let signature = self.keys.sign(attestation_message.as_bytes());

        Ok(SealedBid {
            bid_id,
            auction_id,
            sealed_data,
            timestamp: Utc::now(),
            attestation: signature.to_bytes(),
        })
    }

    /// Unseal a bid inside the enclave
    pub fn unseal_bid(&self, sealed_bid: &SealedBid) -> Result<BidData> {
        let decrypted = self.keys.decrypt(&sealed_bid.sealed_data)?;
        BidData::from_bytes(&decrypted)
    }

    /// Process multiple sealed bids and determine the winner
    pub fn process_bids(&self, sealed_bids: Vec<SealedBid>) -> Result<processor::AuctionResult> {
        processor::process_auction(self, sealed_bids)
    }
}

impl Default for Enclave {
    fn default() -> Self {
        Self::new()
    }
}

