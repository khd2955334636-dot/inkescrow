#!/usr/bin/env bash
# InkEscrow: build + test + deploy to Stellar TESTNET only. No mainnet, no real funds.
# Run on the InstaBox heavy machine (4C/8G) from the repo root.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v cargo >/dev/null || {
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
}
rustup target add wasm32v1-none
command -v stellar >/dev/null || curl -fsSL https://github.com/stellar/stellar-cli/raw/main/install.sh | sh
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
stellar --version; rustc --version

cd contracts/ink-escrow
cargo test
stellar contract build
ls -lh target/wasm32v1-none/release/ink_escrow.wasm
cd ../..

# Testnet identities, Friendbot-funded (free test XLM only).
stellar keys generate ink-editor --network testnet --fund --overwrite || true
stellar keys generate ink-author --network testnet --fund --overwrite || true
TOKEN=$(stellar contract id asset --asset native --network testnet)
echo "Native XLM SAC (testnet): $TOKEN"

CONTRACT_ID=$(stellar contract deploy \
  --wasm contracts/ink-escrow/target/wasm32v1-none/release/ink_escrow.wasm \
  --source-account ink-editor --network testnet \
  -- --token "$TOKEN")
echo "CONTRACT_ID=$CONTRACT_ID"
echo "$CONTRACT_ID" > CONTRACT_ID.txt
echo "Explorer: https://stellar.expert/explorer/testnet/contract/$CONTRACT_ID"
