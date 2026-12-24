# Build Rust Core to WebAssembly (requires Rust + wasm-pack)
# Install toolchain:
#   winget install Rustlang.Rustup
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-pack

$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try {
    if (-not (Get-Command wasm-pack -ErrorAction SilentlyContinue)) {
        Write-Error "wasm-pack not found. Install Rust & wasm-pack first."
    }
    wasm-pack build --target web --release --out-dir pkg
    Write-Host "Built rust-core/pkg/flavour_core_bg.wasm successfully."
} finally {
    Pop-Location
}
