use crate::crypto::EnclaveKeys;
use crate::enclave::SealedBid;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const DATA_DIR: &str = "data";
const ENCLAVE_KEYS_FILE: &str = "enclave_keys.json";
const AUCTIONS_FILE: &str = "auctions.json";
const BIDS_FILE: &str = "bids.json";

/// Persistent storage manager
pub struct Storage {
    data_dir: PathBuf,
}

impl Storage {
    /// Create a new storage manager
    pub fn new() -> Result<Self> {
        let data_dir = PathBuf::from(DATA_DIR);
        fs::create_dir_all(&data_dir)?;

        Ok(Storage { data_dir })
    }

    /// Save enclave keys to disk
    pub fn save_enclave_keys(&self, keys: &EnclaveKeys) -> Result<()> {
        let path = self.data_dir.join(ENCLAVE_KEYS_FILE);
        let json = serde_json::to_string_pretty(keys)?;
        fs::write(path, json)?;
        Ok(())
    }

    /// Load enclave keys from disk
    pub fn load_enclave_keys(&self) -> Result<EnclaveKeys> {
        let path = self.data_dir.join(ENCLAVE_KEYS_FILE);
        if !path.exists() {
            return Err(anyhow!("Enclave keys not found. Create a new auction first."));
        }
        let json = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&json)?)
    }

    /// Save all auctions
    pub fn save_auctions(&self, auctions: &[AuctionState]) -> Result<()> {
        let path = self.data_dir.join(AUCTIONS_FILE);
        let json = serde_json::to_string_pretty(auctions)?;
        fs::write(path, json)?;
        Ok(())
    }

    /// Load all auctions
    pub fn load_auctions(&self) -> Result<Vec<AuctionState>> {
        let path = self.data_dir.join(AUCTIONS_FILE);
        if !path.exists() {
            return Ok(vec![]);
        }
        let json = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&json)?)
    }

    /// Save all bids
    pub fn save_bids(&self, bids: &[SealedBid]) -> Result<()> {
        let path = self.data_dir.join(BIDS_FILE);
        let json = serde_json::to_string_pretty(bids)?;
        fs::write(path, json)?;
        Ok(())
    }

    /// Load all bids
    pub fn load_bids(&self) -> Result<Vec<SealedBid>> {
        let path = self.data_dir.join(BIDS_FILE);
        if !path.exists() {
            return Ok(vec![]);
        }
        let json = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&json)?)
    }

    /// Check if enclave keys exist
    pub fn enclave_exists(&self) -> bool {
        self.data_dir.join(ENCLAVE_KEYS_FILE).exists()
    }
}

impl Default for Storage {
    fn default() -> Self {
        Self::new().expect("Failed to create storage")
    }
}

/// State of an auction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuctionState {
    pub auction_id: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub status: AuctionStatus,
    pub min_bid: Option<u64>,
    pub duration_secs: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<crate::enclave::processor::AuctionResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AuctionStatus {
    Open,
    Closed,
}

impl AuctionState {
    pub fn new(auction_id: String, min_bid: Option<u64>, duration_secs: Option<u64>) -> Self {
        AuctionState {
            auction_id,
            created_at: chrono::Utc::now(),
            status: AuctionStatus::Open,
            min_bid,
            duration_secs,
            result: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.status == AuctionStatus::Open
    }

    pub fn close(&mut self, result: crate::enclave::processor::AuctionResult) {
        self.status = AuctionStatus::Closed;
        self.result = Some(result);
    }
}

