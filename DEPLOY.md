# Phase 2 deploy runbook (InstaBox heavy machine)

```bash
# toolchain (once)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source ~/.cargo/env
rustup target add wasm32v1-none
cargo install --locked stellar-cli   # heavy; or prebuilt release binary

cd contracts/ink-escrow
cargo test
stellar contract build

# testnet identity, Friendbot-funded (no real money)
stellar keys generate ink-editor --network testnet --fund
stellar keys generate ink-author --network testnet --fund

# native XLM SAC on testnet: resolve, do not hardcode from memory
stellar contract id asset --asset native --network testnet

stellar contract deploy \
  --wasm target/wasm32v1-none/release/ink_escrow.wasm \
  --source-account ink-editor --network testnet \
  -- --token <NATIVE_SAC_ID>
# record CONTRACT_ID + deploy tx hash here after run
```

Secrets: keys live in ~/.config/stellar on the build machine only,
never committed, never pasted in chat.
