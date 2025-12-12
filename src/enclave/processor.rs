use super::{BidData, Enclave, SealedBid};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

/// Result of processing an auction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuctionResult {
    pub winner: Option<WinningBid>,
    pub total_bids: usize,
    pub all_bids: Vec<RevealedBid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WinningBid {
    pub bidder_id: String,
    pub amount: u64,
    pub bid_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevealedBid {
    pub bid_id: String,
    pub bidder_id: String,
    pub amount: u64,
}

/// Process all sealed bids inside the enclave and determine the winner
pub fn process_auction(enclave: &Enclave, sealed_bids: Vec<SealedBid>) -> Result<AuctionResult> {
    if sealed_bids.is_empty() {
        return Ok(AuctionResult {
            winner: None,
            total_bids: 0,
            all_bids: vec![],
        });
    }

    // Decrypt all bids inside the "secure enclave"
    let mut decrypted_bids: Vec<(String, BidData)> = Vec::new();
    
    for sealed_bid in &sealed_bids {
        match enclave.unseal_bid(sealed_bid) {
            Ok(bid_data) => {
                decrypted_bids.push((sealed_bid.bid_id.clone(), bid_data));
            }
            Err(e) => {
                eprintln!("Warning: Failed to decrypt bid {}: {}", sealed_bid.bid_id, e);
                continue;
            }
        }
    }

    if decrypted_bids.is_empty() {
        return Err(anyhow!("No valid bids could be decrypted"));
    }

    // Find the highest bid
    let winner = decrypted_bids
        .iter()
        .max_by_key(|(_, bid)| bid.amount)
        .map(|(bid_id, bid)| WinningBid {
            bidder_id: bid.bidder_id.clone(),
            amount: bid.amount,
            bid_id: bid_id.clone(),
        });

    // Prepare all revealed bids (for transparency)
    let all_bids = decrypted_bids
        .into_iter()
        .map(|(bid_id, bid)| RevealedBid {
            bid_id,
            bidder_id: bid.bidder_id,
            amount: bid.amount,
        })
        .collect();

    Ok(AuctionResult {
        winner,
        total_bids: sealed_bids.len(),
        all_bids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auction_processing() {
        let enclave = Enclave::new();
        
        let bid1 = enclave.seal_bid("auction1".to_string(), "alice".to_string(), 500).unwrap();
        let bid2 = enclave.seal_bid("auction1".to_string(), "bob".to_string(), 750).unwrap();
        let bid3 = enclave.seal_bid("auction1".to_string(), "charlie".to_string(), 600).unwrap();

        let result = process_auction(&enclave, vec![bid1, bid2, bid3]).unwrap();

        assert_eq!(result.total_bids, 3);
        assert!(result.winner.is_some());
        
        let winner = result.winner.unwrap();
        assert_eq!(winner.bidder_id, "bob");
        assert_eq!(winner.amount, 750);
    }
}

