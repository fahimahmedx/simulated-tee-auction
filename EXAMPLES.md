# TEE Auction Examples

## Quick Start

### Run the Demo
```bash
./demo.sh
```

This runs a complete auction with 4 bidders and shows the winner.

## Example Scenarios

### Scenario 1: Basic Auction

```bash
# Create auction
cargo run -- create --min-bid 100

# Submit bids
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 500
cargo run -- bid --auction-id auction_1 --bidder Bob --amount 750

# Close and reveal
cargo run -- close --auction-id auction_1
```

**Expected Result:** Bob wins with 750

### Scenario 2: Below Minimum Bid (Error)

```bash
# Create auction with minimum
cargo run -- create --min-bid 1000

# Try to bid below minimum
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 500
```

**Expected Result:** Error - "Bid amount 500 is below minimum 1000"

### Scenario 3: Bid on Closed Auction (Error)

```bash
# Create and close auction
cargo run -- create
cargo run -- close --auction-id auction_1

# Try to bid on closed auction
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 500
```

**Expected Result:** Error - "Auction is closed"

### Scenario 4: Multiple Auctions

```bash
# Create two auctions
cargo run -- create --min-bid 100
cargo run -- create --min-bid 500

# Bid on first auction
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 200

# Bid on second auction
cargo run -- bid --auction-id auction_2 --bidder Bob --amount 600

# List all auctions
cargo run -- list
```

**Expected Result:** Two separate auctions with different bids

### Scenario 5: Auction with No Bids

```bash
# Create auction
cargo run -- create --min-bid 100

# Close immediately without bids
cargo run -- close --auction-id auction_1
```

**Expected Result:** "No bids were submitted"

## Inspecting the System

### View Encrypted Bids
```bash
# After submitting bids, view the encrypted storage
cat data/bids.json
```

You'll see hex-encoded ciphertext that cannot be read without the enclave key.

### View Enclave Keys
```bash
# View the enclave's cryptographic keys
cat data/enclave_keys.json
```

**Security Note:** In a real TEE, these keys would NEVER be accessible outside the secure enclave!

### View Auction State
```bash
# View all auction metadata
cat data/auctions.json
```

This shows auction info, but NOT bid amounts until closed.

## Testing Edge Cases

### Test 1: Tie Scenario
```bash
cargo run -- create
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 500
cargo run -- bid --auction-id auction_1 --bidder Bob --amount 500
cargo run -- close --auction-id auction_1
```

**Behavior:** First bid processed wins (implementation-dependent)

### Test 2: Single Bidder
```bash
cargo run -- create --min-bid 100
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 150
cargo run -- close --auction-id auction_1
```

**Expected Result:** Alice wins by default

### Test 3: Very Large Bids
```bash
cargo run -- create
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 18446744073709551615
cargo run -- close --auction-id auction_1
```

**Expected Result:** Works (u64 max value)

## Performance Testing

### Test with Many Bidders
```bash
# Create auction
cargo run -- create

# Submit 10 bids
for i in {1..10}; do
  cargo run -- bid --auction-id auction_1 --bidder "Bidder$i" --amount $((RANDOM % 1000 + 100))
done

# Close and see results
cargo run -- close --auction-id auction_1
```

## Privacy Verification

### Verify Bids Are Sealed
```bash
# Submit a bid
cargo run -- create
cargo run -- bid --auction-id auction_1 --bidder "SecretBidder" --amount 99999

# Try to find the amount in storage (you won't see 99999 in plaintext)
grep -r "99999" data/

# You'll only see it in auctions.json AFTER closing
cargo run -- close --auction-id auction_1
grep -r "99999" data/
```

**Demonstrates:** Bids are encrypted until reveal phase

## Cleanup

### Reset Everything
```bash
# Remove all data
rm -rf data/

# Next run will create a new enclave
cargo run -- create
```

## Understanding TEE Properties

### What Makes This TEE-like?

1. **Sealed Storage**: Bids are encrypted with enclave-specific key
2. **Attestation**: Each bid has a signature proving it came from the enclave
3. **Isolated Processing**: Bid decryption happens only during reveal
4. **Confidentiality**: Encrypted bids cannot be read without enclave key

### What's Different from Real TEE?

| This Simulator | Real TEE (SGX/SEV/Nitro) |
|----------------|-------------------------|
| Logical module isolation | Hardware memory encryption |
| Self-signed attestation | CPU-signed remote attestation |
| File-based sealed storage | Platform-bound encryption |
| Process-level security | Hardware-enforced isolation |
| Trust the operator | Trust only the hardware |

## Next Steps

1. **Deploy to Real TEE**: Port to Intel SGX or AWS Nitro Enclaves
2. **Add Blockchain**: Integrate with Ethereum for immutable audit trail
3. **Web Interface**: Build a React frontend for easier interaction
4. **Second-Price Auction**: Implement Vickrey auction mechanism
5. **Time-Based Closing**: Auto-close auctions after duration expires

## Troubleshooting

### Error: "Auction not found"
Make sure you're using the correct auction ID (e.g., `auction_1`, not `1`)

### Error: "Enclave keys not found"
Run `cargo run -- create` first to initialize the enclave

### Error: "Failed to decrypt bid"
The enclave keys may have been corrupted. Try `rm -rf data/` and start fresh

## Contributing

Feel free to extend this system with:
- Multi-round auctions
- Reserve prices
- Bid deposits
- Automatic refunds
- Auction templates
- Batch auction processing

