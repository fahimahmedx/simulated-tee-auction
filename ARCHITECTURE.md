# TEE Auction Architecture

## System Overview

The TEE Auction System is a Rust-based implementation that simulates a Trusted Execution Environment for conducting sealed-bid auctions.

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                         User / CLI                          │
│                     (Command Interface)                      │
└──────────────────┬──────────────────────────────────────────┘
                   │
                   │ Commands: create, bid, close, status, list
                   │
┌──────────────────▼──────────────────────────────────────────┐
│                    Auction Manager                           │
│  ┌────────────────────────────────────────────────────┐    │
│  │ • Create new auctions with rules                   │    │
│  │ • Validate bid submissions                         │    │
│  │ • Coordinate with enclave for sealing/unsealing    │    │
│  │ • Trigger auction closure and winner determination │    │
│  │ • Manage auction lifecycle                         │    │
│  └────────────────────────────────────────────────────┘    │
└──────────────┬─────────────────────────┬────────────────────┘
               │                         │
               │                         │
┌──────────────▼─────────────┐  ┌───────▼────────────────────┐
│   Simulated TEE Enclave    │  │   Storage Layer            │
│  ┌──────────────────────┐  │  │  ┌──────────────────────┐ │
│  │ Cryptography Module  │  │  │  │ auctions.json        │ │
│  │ • AES-256-GCM        │  │  │  │ • Metadata           │ │
│  │ • Ed25519 signatures │  │  │  │ • Status             │ │
│  │ • Key generation     │  │  │  │ • Results (after)    │ │
│  └──────────────────────┘  │  │  └──────────────────────┘ │
│                             │  │                            │
│  ┌──────────────────────┐  │  │  ┌──────────────────────┐ │
│  │ Enclave Operations   │  │  │  │ bids.json            │ │
│  │ • Seal bids          │  │  │  │ • Encrypted bids     │ │
│  │ • Unseal bids        │  │  │  │ • Nonces             │ │
│  │ • Process winner     │  │  │  │ • Attestations       │ │
│  └──────────────────────┘  │  │  └──────────────────────┘ │
│                             │  │                            │
│  ┌──────────────────────┐  │  │  ┌──────────────────────┐ │
│  │ Bid Processor        │  │  │  │ enclave_keys.json    │ │
│  │ • Decrypt all bids   │  │  │  │ • Signing key        │ │
│  │ • Compare amounts    │  │  │  │ • Encryption key     │ │
│  │ • Determine winner   │  │  │  │ (32 bytes each)      │ │
│  └──────────────────────┘  │  │  └──────────────────────┘ │
└────────────────────────────┘  └────────────────────────────┘
```

## Data Flow

### 1. Auction Creation

```
User → CLI → AuctionManager
                  │
                  ├─→ Enclave: Initialize (if first run)
                  │              └─→ Generate keys
                  │                     └─→ Storage: Save keys
                  │
                  └─→ Storage: Save auction metadata
                           └─→ Return auction_id
```

### 2. Bid Submission (Sealing)

```
User → CLI → AuctionManager
                  │
                  ├─→ Validate: Is auction open?
                  ├─→ Validate: Meets minimum bid?
                  │
                  └─→ Enclave: seal_bid(auction_id, bidder, amount)
                           │
                           ├─→ Create BidData struct
                           ├─→ Serialize to JSON bytes
                           ├─→ Encrypt with AES-256-GCM
                           │      └─→ Generate random nonce
                           │      └─→ Produce ciphertext + auth tag
                           ├─→ Sign with Ed25519 (attestation)
                           │
                           └─→ Return SealedBid
                                    │
                                    └─→ Storage: Append to bids.json
```

### 3. Auction Closure (Unsealing & Winner Determination)

```
User → CLI → AuctionManager
                  │
                  ├─→ Validate: Auction exists and is open
                  ├─→ Storage: Load all bids for this auction
                  │
                  └─→ Enclave: process_bids(sealed_bids[])
                           │
                           ├─→ For each sealed bid:
                           │      ├─→ Decrypt with enclave key
                           │      ├─→ Deserialize BidData
                           │      └─→ Collect (bid_id, BidData)
                           │
                           ├─→ Find max by amount
                           ├─→ Create WinningBid struct
                           ├─→ Create AuctionResult
                           │
                           └─→ Return result
                                    │
                                    └─→ AuctionManager
                                         └─→ Storage: Update auction with result
                                              └─→ CLI: Display winner
```

## Security Model

### Cryptographic Primitives

```
┌─────────────────────────────────────────────────────────┐
│                 Enclave Key Material                     │
├─────────────────────────────────────────────────────────┤
│                                                          │
│  Signing Key (Ed25519)          Encryption Key (AES)    │
│  ├─ 32 bytes random             ├─ 32 bytes random      │
│  ├─ Generated once               ├─ Generated once       │
│  └─ Used for attestation        └─ Used for bid sealing │
│                                                          │
│  VerifyingKey (Public)           AES-GCM Context         │
│  ├─ Derived from signing key    ├─ 256-bit key          │
│  └─ Can be shared                ├─ 96-bit nonce (per bid)│
│                                  └─ 128-bit auth tag     │
└─────────────────────────────────────────────────────────┘
```

### Bid Sealing Process

```
Plaintext Bid Data
    │
    ├─→ bidder_id: "Alice"
    ├─→ amount: 500
    └─→ timestamp: "2025-12-12T..."
         │
         └─→ JSON serialize
              │
              └─→ [bytes]
                   │
                   └─→ AES-256-GCM Encrypt
                        │ (with enclave key)
                        │
                        ├─→ Generate random 96-bit nonce
                        ├─→ Encrypt plaintext
                        └─→ Compute authentication tag
                             │
                             └─→ SealedData
                                  ├─→ nonce: [hex]
                                  └─→ ciphertext: [hex]
                                       │
                                       └─→ Stored to disk
```

### Privacy Guarantees

| Threat | Protection | Limitation (Simulation) |
|--------|-----------|------------------------|
| Bidder A reads Bidder B's amount | ✅ Encrypted at rest | ⚠️ Operator has key file |
| Tampering with sealed bids | ✅ Authenticated encryption (GCM) | ✅ Cryptographically secure |
| Forged bids | ✅ Ed25519 attestation | ⚠️ Self-signed (no HW root) |
| Early reveal before close | ✅ Enclave-only decryption | ⚠️ Operator could decrypt early |
| Replay attacks | ✅ Unique nonces + timestamps | ✅ Secure |

## Component Details

### Auction Manager (`src/auction.rs`)

**Responsibilities:**
- Auction lifecycle management
- Input validation
- Coordination between enclave and storage
- Business logic enforcement

**Key Functions:**
```rust
create_auction(min_bid, duration) → auction_id
submit_bid(auction_id, bidder, amount) → bid_id
close_auction(auction_id) → Result
get_auction(auction_id) → AuctionState
list_auctions() → Vec<AuctionState>
```

### Enclave (`src/enclave/mod.rs`)

**Responsibilities:**
- Cryptographic operations
- Bid sealing/unsealing
- Key management
- Attestation generation

**Key Functions:**
```rust
new() → Enclave (generates keys)
from_keys(keys) → Enclave
seal_bid(auction_id, bidder, amount) → SealedBid
unseal_bid(sealed_bid) → BidData
process_bids(sealed_bids) → AuctionResult
```

### Bid Processor (`src/enclave/processor.rs`)

**Responsibilities:**
- Batch bid decryption
- Winner determination algorithm
- Result compilation

**Algorithm:**
```rust
fn process_auction(enclave, sealed_bids) → AuctionResult {
    1. For each sealed_bid:
         - Decrypt using enclave key
         - Collect (bid_id, BidData)
    
    2. Find maximum:
         - winner = max_by_key(bid.amount)
    
    3. Create result:
         - winner: WinningBid
         - all_bids: Vec<RevealedBid>
         - total_bids: count
    
    4. Return AuctionResult
}
```

### Storage (`src/storage.rs`)

**Responsibilities:**
- JSON file persistence
- Data serialization/deserialization
- File I/O operations

**Storage Schema:**

```json
// auctions.json
[
  {
    "auction_id": "auction_1",
    "created_at": "2025-12-12T...",
    "status": "Open" | "Closed",
    "min_bid": 100,
    "duration_secs": 3600,
    "result": null | { ... }
  }
]

// bids.json
[
  {
    "bid_id": "bid_abc...",
    "auction_id": "auction_1",
    "sealed_data": {
      "nonce": "7d3a701e...",
      "ciphertext": "a670a08c..."
    },
    "timestamp": "2025-12-12T...",
    "attestation": "b5b21cc5..."
  }
]

// enclave_keys.json
{
  "signing_key": "662215c2...",    // 32 bytes hex
  "encryption_key": "a1b2c3d4..."  // 32 bytes hex
}
```

## Simulation vs Real TEE

### What We Simulate

✅ **Sealed Storage**: Bids encrypted with enclave-specific key  
✅ **Attestation**: Cryptographic signatures on sealed bids  
✅ **Isolated Processing**: Decryption only during reveal  
✅ **Confidentiality**: Encrypted data at rest  

### What Real TEE Provides (SGX/SEV/Nitro)

🔒 **Hardware Memory Encryption**: Enclave memory encrypted by CPU  
🔒 **Remote Attestation**: CPU-signed proof of code identity  
🔒 **Platform Binding**: Keys tied to hardware, never extractable  
🔒 **Side-Channel Resistance**: Hardware defenses against timing attacks  
🔒 **Audit & Verification**: Verifiable build reproducibility  

## Deployment Paths

### Current: MacBook Simulation
```
Rust Process
└─→ Logical Enclave Module
    └─→ Cryptographic Operations
        └─→ Trust: Process owner
```

### Production: Intel SGX
```
Linux Host
└─→ SGX Driver
    └─→ Hardware Enclave
        └─→ Encrypted Memory
            └─→ Trust: Intel CPU
```

### Production: AWS Nitro Enclaves
```
EC2 Instance
└─→ Nitro Hypervisor
    └─→ Isolated Enclave VM
        └─→ No network/disk
            └─→ Trust: AWS Nitro
```

## Performance Characteristics

### Time Complexity

| Operation | Complexity | Notes |
|-----------|-----------|-------|
| Create auction | O(1) | Append to JSON |
| Submit bid | O(1) | Encrypt + append |
| Close auction | O(n) | Decrypt n bids + find max |
| Get status | O(m) | Load m auctions |
| List auctions | O(m) | Load all auctions |

Where:
- n = number of bids in auction
- m = total number of auctions

### Space Complexity

| Data | Size per Item | Notes |
|------|--------------|-------|
| Enclave keys | 64 bytes | One-time |
| Auction metadata | ~200 bytes | Per auction |
| Sealed bid | ~150 bytes + ciphertext | Per bid |
| Ciphertext overhead | ~16 bytes | GCM auth tag |

## Extension Points

### 1. Add Time-Based Auto-Close
```rust
// Check if auction expired
if now() > created_at + duration {
    auto_close_auction(auction_id);
}
```

### 2. Add Reserve Price
```rust
if winner.amount < reserve_price {
    return NoSale;
}
```

### 3. Add Second-Price (Vickrey)
```rust
let winner = max_bid;
let price = second_max_bid;
return (winner.bidder, price);
```

### 4. Add Blockchain Integration
```rust
// After closing
let tx = publish_to_blockchain(
    auction_id,
    winner,
    merkle_root(all_bids)
);
```

### 5. Add Remote Attestation
```rust
// For real TEE deployment
let quote = sgx_get_quote(enclave_report);
let verified = verify_quote_with_ias(quote);
```

## Testing Strategy

1. **Unit Tests**: Each module has internal tests
2. **Integration Tests**: Full auction flow
3. **Property Tests**: Invariants (winner always highest)
4. **Security Tests**: Verify encryption, signatures
5. **Performance Tests**: Large number of bids

## Monitoring & Observability

For production deployment, add:
- Logging of all operations
- Metrics (bids/sec, auction duration)
- Alerts (failed decryptions, invalid signatures)
- Audit trail (immutable log of all actions)

---

**For more details, see:**
- `README.md` - User guide and quick start
- `EXAMPLES.md` - Usage examples and scenarios
- Source code comments - Implementation details

