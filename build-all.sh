#!/bin/bash
echo "🔨 Linux..."
cargo build --release --target x86_64-unknown-linux-gnu

echo "🔨 Windows..."
cargo build --release --target x86_64-pc-windows-gnu

echo "🔨 macOS Intel..."
cargo build --release --target x86_64-apple-darwin

echo "🔨 macOS Silicon..."
cargo build --release --target aarch64-apple-darwin

echo "✅ Binarios en target/"
