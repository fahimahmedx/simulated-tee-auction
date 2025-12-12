mod auction;
mod cli;
mod crypto;
mod enclave;
mod storage;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Create { min_bid, duration } => {
            let mut manager = auction::AuctionManager::new()?;
            let auction_id = manager.create_auction(min_bid, duration)?;

            println!("\n🎯 Auction Created Successfully!");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("Auction ID: {}", auction_id);
            if let Some(min) = min_bid {
                println!("Minimum Bid: {}", min);
            }
            if let Some(dur) = duration {
                println!("Duration: {} seconds", dur);
            }
            println!("Status: Open");
            println!("\nBidders can now submit sealed bids using:");
            println!("  cargo run -- bid --auction-id {} --bidder <name> --amount <amount>", auction_id);
        }

        Commands::Bid {
            auction_id,
            bidder,
            amount,
        } => {
            let mut manager = auction::AuctionManager::new()?;
            let bid_id = manager.submit_bid(&auction_id, bidder.clone(), amount)?;

            println!("\n✅ Bid Submitted Successfully!");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("Bid ID: {}", bid_id);
            println!("Auction: {}", auction_id);
            println!("Bidder: {}", bidder);
            println!("Amount: {} (sealed - encrypted in TEE)", amount);
            println!("\n🔒 Your bid is encrypted and stored securely.");
            println!("   Only the TEE enclave can decrypt it during the reveal phase.");
        }

        Commands::Close { auction_id } => {
            let mut manager = auction::AuctionManager::new()?;
            manager.close_auction(&auction_id)?;
            
            let auction = manager.get_auction(&auction_id)?;

            println!("\n🏁 Auction Closed!");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

            if let Some(result) = auction.result {
                if let Some(ref winner) = result.winner {
                    println!("🏆 Winner: {}", winner.bidder_id);
                    println!("💰 Winning Bid: {}", winner.amount);
                    println!("📝 Bid ID: {}", winner.bid_id);
                } else {
                    println!("No bids were submitted.");
                }

                println!("\n📊 All Bids Revealed:");
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                for (i, bid) in result.all_bids.iter().enumerate() {
                    let marker = if Some(&bid.bidder_id) == result.winner.as_ref().map(|w| &w.bidder_id) {
                        "👑"
                    } else {
                        "  "
                    };
                    println!("{} {}. {} - Amount: {}", marker, i + 1, bid.bidder_id, bid.amount);
                }
            }

            println!("\nView full details with:");
            println!("  cargo run -- status --auction-id {}", auction_id);
        }

        Commands::Status { auction_id } => {
            let manager = auction::AuctionManager::new()?;
            let auction = manager.get_auction(&auction_id)?;
            let bid_count = manager.get_bid_count(&auction_id)?;

            println!("\n📋 Auction Status");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("Auction ID: {}", auction.auction_id);
            println!("Status: {:?}", auction.status);
            println!("Created: {}", auction.created_at.format("%Y-%m-%d %H:%M:%S UTC"));
            
            if let Some(min) = auction.min_bid {
                println!("Minimum Bid: {}", min);
            }
            if let Some(dur) = auction.duration_secs {
                println!("Duration: {} seconds", dur);
            }
            
            println!("Total Bids: {}", bid_count);

            if let Some(result) = auction.result {
                println!("\n🏆 Results:");
                println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                
                if let Some(winner) = result.winner {
                    println!("Winner: {}", winner.bidder_id);
                    println!("Winning Amount: {}", winner.amount);
                } else {
                    println!("No winner (no valid bids)");
                }

                println!("\n📊 All Bids:");
                for bid in result.all_bids {
                    println!("  • {} - {}", bid.bidder_id, bid.amount);
                }
            } else {
                println!("\n🔒 Bids are sealed until the auction closes.");
            }
        }

        Commands::List => {
            let manager = auction::AuctionManager::new()?;
            let auctions = manager.list_auctions()?;

            if auctions.is_empty() {
                println!("\nNo auctions found. Create one with:");
                println!("  cargo run -- create --min-bid 100");
                return Ok(());
            }

            println!("\n📋 All Auctions");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

            for auction in auctions {
                let status_icon = match auction.status {
                    storage::AuctionStatus::Open => "🟢",
                    storage::AuctionStatus::Closed => "🔴",
                };

                println!("\n{} {} - {:?}", status_icon, auction.auction_id, auction.status);
                println!("   Created: {}", auction.created_at.format("%Y-%m-%d %H:%M:%S"));
                
                if let Some(result) = &auction.result {
                    if let Some(winner) = &result.winner {
                        println!("   Winner: {} ({})", winner.bidder_id, winner.amount);
                    }
                }
            }

            println!();
        }
    }

    Ok(())
}

