use crate::enclave::{Enclave, SealedBid};
use crate::storage::{AuctionState, Storage};
use anyhow::{anyhow, Result};

/// Auction manager orchestrating the auction lifecycle
pub struct AuctionManager {
    storage: Storage,
    enclave: Enclave,
}

impl AuctionManager {
    /// Create a new auction manager
    pub fn new() -> Result<Self> {
        let storage = Storage::new()?;

        // Load or create enclave
        let enclave = if storage.enclave_exists() {
            let keys = storage.load_enclave_keys()?;
            Enclave::from_keys(keys)
        } else {
            let enclave = Enclave::new();
            storage.save_enclave_keys(enclave.keys())?;
            println!("✓ New TEE enclave initialized");
            println!("  Attestation key: {}", hex::encode(enclave.attestation_key().as_bytes()));
            enclave
        };

        Ok(AuctionManager { storage, enclave })
    }

    /// Create a new auction
    pub fn create_auction(&mut self, min_bid: Option<u64>, duration_secs: Option<u64>) -> Result<String> {
        let mut auctions = self.storage.load_auctions()?;
        
        let auction_id = format!("auction_{}", auctions.len() + 1);
        let auction = AuctionState::new(auction_id.clone(), min_bid, duration_secs);
        
        auctions.push(auction);
        self.storage.save_auctions(&auctions)?;

        Ok(auction_id)
    }

    /// Submit a sealed bid to an auction
    pub fn submit_bid(&mut self, auction_id: &str, bidder_id: String, amount: u64) -> Result<String> {
        // Check if auction exists and is open
        let auctions = self.storage.load_auctions()?;
        let auction = auctions
            .iter()
            .find(|a| a.auction_id == auction_id)
            .ok_or_else(|| anyhow!("Auction not found"))?;

        if !auction.is_open() {
            return Err(anyhow!("Auction is closed"));
        }

        // Check minimum bid
        if let Some(min_bid) = auction.min_bid {
            if amount < min_bid {
                return Err(anyhow!("Bid amount {} is below minimum {}", amount, min_bid));
            }
        }

        // Seal the bid in the enclave
        let sealed_bid = self.enclave.seal_bid(auction_id.to_string(), bidder_id, amount)?;
        let bid_id = sealed_bid.bid_id.clone();

        // Save the sealed bid
        let mut bids = self.storage.load_bids()?;
        bids.push(sealed_bid);
        self.storage.save_bids(&bids)?;

        Ok(bid_id)
    }

    /// Close an auction and reveal the winner
    pub fn close_auction(&mut self, auction_id: &str) -> Result<()> {
        let mut auctions = self.storage.load_auctions()?;
        let auction = auctions
            .iter_mut()
            .find(|a| a.auction_id == auction_id)
            .ok_or_else(|| anyhow!("Auction not found"))?;

        if !auction.is_open() {
            return Err(anyhow!("Auction is already closed"));
        }

        // Load all bids for this auction
        let all_bids = self.storage.load_bids()?;
        let auction_bids: Vec<SealedBid> = all_bids
            .into_iter()
            .filter(|b| b.auction_id == auction_id)
            .collect();

        // Process bids in the enclave
        let result = self.enclave.process_bids(auction_bids)?;

        // Update auction state
        auction.close(result);
        self.storage.save_auctions(&auctions)?;

        Ok(())
    }

    /// Get auction status
    pub fn get_auction(&self, auction_id: &str) -> Result<AuctionState> {
        let auctions = self.storage.load_auctions()?;
        auctions
            .into_iter()
            .find(|a| a.auction_id == auction_id)
            .ok_or_else(|| anyhow!("Auction not found"))
    }

    /// List all auctions
    pub fn list_auctions(&self) -> Result<Vec<AuctionState>> {
        self.storage.load_auctions()
    }

    /// Get bid count for an auction
    pub fn get_bid_count(&self, auction_id: &str) -> Result<usize> {
        let bids = self.storage.load_bids()?;
        Ok(bids.iter().filter(|b| b.auction_id == auction_id).count())
    }
}

impl Default for AuctionManager {
    fn default() -> Self {
        Self::new().expect("Failed to create auction manager")
    }
}

