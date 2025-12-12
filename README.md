# Simulated TEE Auction System

A **Trusted Execution Environment (TEE)** based sealed-bid auction simulator built in Rust. This project demonstrates how TEEs can enable privacy-preserving auctions where bids remain confidential until the reveal phase.

The goal for this project was for me to learn how TEE concepts can be applied to real world projects.

## 🎯 Overview

This system simulates a TEE-based auction where:
- **Bids are sealed** (encrypted) when submitted
- **Only the TEE enclave** can decrypt and process bids
- **Winner is determined** by the highest bid in a first-price sealed auction
- **All bids are revealed** transparently after closing

## 🔐 TEE Concepts Demonstrated

### What is a TEE?

A Trusted Execution Environment is a secure area of a processor that guarantees:
1. **Code and data confidentiality** - encrypted memory
2. **Code and data integrity** - tamper-proof execution
3. **Remote attestation** - cryptographic proof of honest execution

### How This Simulation Works

| Real TEE | This Simulation |
|----------|----------------|
| Hardware-enforced memory isolation | Logical module separation |
| CPU-signed remote attestation | Self-signed enclave certificates |
| Platform-bound sealed storage | AES-256-GCM encrypted JSON files |
| SGX/SEV/Nitro hardware | Rust cryptography libraries |

### Privacy Model

**✅ What IS Private:**
- Bid amounts are encrypted at rest (AES-256-GCM)
- Encrypted bids cannot be read without enclave keys
- Bidders cannot see each other's bids before reveal

**⚠️ Simulation Limitation:**
- The auction operator has access to `data/enclave_keys.json`
- In a real TEE deployment, keys never leave the secure enclave
- Hardware TEEs provide memory encryption and remote attestation

**Trust Assumption:** The operator is honest and doesn't peek at the keys.

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))
- macOS, Linux, or Windows

### Installation

```bash
# Clone or navigate to the project
cd simulated-tee-auction

# Build the project
cargo build --release
```

### Basic Usage

```bash
# 1. Create an auction
cargo run -- create --min-bid 100

# Output: auction_1

# 2. Submit sealed bids
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 500
cargo run -- bid --auction-id auction_1 --bidder Bob --amount 750
cargo run -- bid --auction-id auction_1 --bidder Charlie --amount 600

# 3. Close auction and reveal winner
cargo run -- close --auction-id auction_1

# 4. View detailed status
cargo run -- status --auction-id auction_1

# 5. List all auctions
cargo run -- list
```

## 📖 Commands

### Create Auction

```bash
cargo run -- create [OPTIONS]

Options:
  --min-bid <AMOUNT>    Minimum bid amount (optional)
  --duration <SECONDS>  Duration in seconds (optional, for display only)
```

Example:
```bash
cargo run -- create --min-bid 100 --duration 3600
```

### Submit Bid

```bash
cargo run -- bid --auction-id <ID> --bidder <NAME> --amount <AMOUNT>
```

Example:
```bash
cargo run -- bid --auction-id auction_1 --bidder Alice --amount 500
```

### Close Auction

```bash
cargo run -- close --auction-id <ID>
```

This triggers the TEE enclave to:
1. Load all sealed bids
2. Decrypt them inside the enclave
3. Determine the highest bid
4. Publish the winner and all bids

### View Status

```bash
cargo run -- status --auction-id <ID>
```

Shows:
- Auction metadata
- Current status (Open/Closed)
- Winner (if closed)
- All revealed bids (if closed)

### List Auctions

```bash
cargo run -- list
```

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────┐
│                      CLI Interface                       │
└────────────────────┬────────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────────┐
│                  Auction Manager                         │
│  • Create auctions                                       │
│  • Accept bids                                           │
│  • Trigger reveals                                       │
└────────────┬────────────────────────────┬────────────────┘
             │                            │
┌────────────▼────────────────┐  ┌────────▼────────────────┐
│   Simulated TEE Enclave     │  │   Persistent Storage    │
│  • Seal bids (encrypt)      │  │  • auctions.json        │
│  • Unseal bids (decrypt)    │  │  • bids.json            │
│  • Process & determine      │  │  • enclave_keys.json    │
│    winner                   │  │                         │
└─────────────────────────────┘  └─────────────────────────┘
```

### Key Components

1. **Enclave Module** (`src/enclave/`)
   - Cryptographic sealing/unsealing of bids
   - Isolated bid processing
   - Winner determination logic

2. **Cryptography** (`src/crypto.rs`)
   - AES-256-GCM for bid encryption
   - Ed25519 for enclave attestation signatures
   - Secure key generation

3. **Auction Manager** (`src/auction.rs`)
   - Orchestrates auction lifecycle
   - Validates bids against rules
   - Coordinates with enclave and storage

4. **Storage** (`src/storage.rs`)
   - JSON-based persistence
   - Encrypted bid storage
   - Auction state management

## 🔬 Example Scenario

```bash
# Create auction
$ cargo run -- create --min-bid 100
✓ New TEE enclave initialized
🎯 Auction Created Successfully!
Auction ID: auction_1

# Alice submits bid
$ cargo run -- bid --auction-id auction_1 --bidder Alice --amount 500
✅ Bid Submitted Successfully!
Bid ID: bid_a1b2c3d4
🔒 Your bid is encrypted and stored securely.

# Bob submits higher bid
$ cargo run -- bid --auction-id auction_1 --bidder Bob --amount 750
✅ Bid Submitted Successfully!

# Charlie submits bid
$ cargo run -- bid --auction-id auction_1 --bidder Charlie --amount 600
✅ Bid Submitted Successfully!

# Close and reveal
$ cargo run -- close --auction-id auction_1
🏁 Auction Closed!
🏆 Winner: Bob
💰 Winning Bid: 750

📊 All Bids Revealed:
👑 1. Bob - Amount: 750
   2. Charlie - Amount: 600
   3. Alice - Amount: 500
```

## 🧪 Testing

Run the built-in tests:

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific module tests
cargo test crypto::tests
cargo test enclave::processor::tests
```

## 📁 Project Structure

```
tee-rfq/
├── Cargo.toml              # Dependencies
├── README.md               # This file
├── src/
│   ├── main.rs            # Entry point
│   ├── cli.rs             # Command-line interface
│   ├── auction.rs         # Auction orchestration
│   ├── crypto.rs          # Cryptographic primitives
│   ├── storage.rs         # Persistent storage
│   └── enclave/
│       ├── mod.rs         # Enclave interface
│       └── processor.rs   # Bid processing logic
└── data/                  # Generated at runtime
    ├── enclave_keys.json  # 🔑 Enclave keypair (keep secret!)
    ├── auctions.json      # Auction metadata
    └── bids.json          # Encrypted sealed bids
```

## 🔐 Security Notes

### Cryptographic Details

- **Encryption**: AES-256-GCM (authenticated encryption)
- **Signatures**: Ed25519 (enclave attestation)
- **Key Generation**: OS random number generator (`OsRng`)

### Threat Model

**Protected Against:**
- ✅ Bidders reading other bids before reveal
- ✅ Tampering with sealed bids (authenticated encryption)
- ✅ Replay attacks (nonces, timestamps)

**NOT Protected Against (simulation only):**
- ❌ Malicious auction operator with filesystem access
- ❌ Side-channel attacks (no hardware isolation)
- ❌ Memory inspection (no enclave memory protection)

**For Production:** Deploy to real TEE hardware (Intel SGX, AMD SEV-SNP, AWS Nitro Enclaves).

## 🚧 Future Enhancements

Potential extensions:
- [ ] Deploy to real TEE hardware (SGX/SEV/Nitro)
- [ ] Remote attestation with verifiable quotes
- [ ] Time-based automatic auction closing
- [ ] Second-price (Vickrey) auction mechanism
- [ ] Blockchain integration for immutable audit trail
- [ ] Multi-signature governance for enclave operations
- [ ] Bid deposits and automatic settlement

## 📚 Learn More

**TEE Technologies:**
- [Intel SGX](https://www.intel.com/content/www/us/en/developer/tools/software-guard-extensions/overview.html)
- [AMD SEV](https://www.amd.com/en/developer/sev.html)
- [AWS Nitro Enclaves](https://aws.amazon.com/ec2/nitro/nitro-enclaves/)

**Rust TEE Development:**
- [Teaclave SGX SDK](https://github.com/apache/incubator-teaclave-sgx-sdk)
- [Fortanix EDP](https://edp.fortanix.com/)
- [Enarx](https://enarx.dev/)

## 📝 License

This project is a demonstration and learning tool. Feel free to use, modify, and learn from it.

---

**Built with ❤️ in Rust**

