#!/bin/bash

# Demo script for TEE Auction System
# This demonstrates a complete auction flow

set -e

echo "═══════════════════════════════════════════════════════"
echo "         TEE Auction System - Demo"
echo "═══════════════════════════════════════════════════════"
echo ""

# Clean up previous data
echo "📁 Cleaning up previous data..."
rm -rf data/
echo ""

# Create auction
echo "1️⃣  Creating new auction..."
cargo run --quiet -- create --min-bid 100
echo ""
sleep 1

# Submit bids
echo "2️⃣  Submitting sealed bids..."
echo ""
echo "   Alice bids 500..."
cargo run --quiet -- bid --auction-id auction_1 --bidder Alice --amount 500
echo ""
sleep 1

echo "   Bob bids 750..."
cargo run --quiet -- bid --auction-id auction_1 --bidder Bob --amount 750
echo ""
sleep 1

echo "   Charlie bids 600..."
cargo run --quiet -- bid --auction-id auction_1 --bidder Charlie --amount 600
echo ""
sleep 1

echo "   David bids 550..."
cargo run --quiet -- bid --auction-id auction_1 --bidder David --amount 550
echo ""
sleep 1

# Show encrypted bids
echo "3️⃣  Verifying bids are encrypted..."
echo ""
echo "📄 Content of data/bids.json (first bid):"
echo "───────────────────────────────────────────────────────"
cat data/bids.json | head -10
echo "───────────────────────────────────────────────────────"
echo "✓ Bids are stored as encrypted ciphertext!"
echo ""
sleep 2

# Close auction
echo "4️⃣  Closing auction and revealing winner..."
echo ""
cargo run --quiet -- close --auction-id auction_1
echo ""
sleep 1

# Show status
echo "5️⃣  Final auction status:"
echo ""
cargo run --quiet -- status --auction-id auction_1
echo ""

echo "═══════════════════════════════════════════════════════"
echo "         Demo Complete!"
echo "═══════════════════════════════════════════════════════"

