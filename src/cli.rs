use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "tee-auction")]
#[command(about = "TEE-based sealed-bid auction system", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new auction
    Create {
        /// Minimum bid amount
        #[arg(long)]
        min_bid: Option<u64>,

        /// Auction duration in seconds
        #[arg(long)]
        duration: Option<u64>,
    },

    /// Submit a sealed bid to an auction
    Bid {
        /// Auction ID
        #[arg(long)]
        auction_id: String,

        /// Your bidder identifier
        #[arg(long)]
        bidder: String,

        /// Bid amount
        #[arg(long)]
        amount: u64,
    },

    /// Close an auction and reveal the winner
    Close {
        /// Auction ID to close
        #[arg(long)]
        auction_id: String,
    },

    /// View auction status and results
    Status {
        /// Auction ID
        #[arg(long)]
        auction_id: String,
    },

    /// List all auctions
    List,
}

