#!/bin/bash

echo "Building Linux release with Docker..."

# Create output directory
mkdir -p release_build/linux-x64

# Build Docker image
docker build -t hidd-linux-builder -f Dockerfile.linux .

# Run container and copy binary
docker run --rm -v $(pwd)/release_build/linux-x64:/output hidd-linux-builder

echo "Linux build completed!"

# For Windows, we'll use cross-compilation
echo "Building Windows release with cross..."

# Install cross if not already installed
if ! command -v cross &> /dev/null; then
    cargo install cross
fi

# Build Windows version
cross build --release --target x86_64-pc-windows-msvc

# Copy Windows binary
mkdir -p release_build/windows-x64
cp target/x86_64-pc-windows-msvc/release/hidd.exe release_build/windows-x64/

echo "Build process completed!"
echo "Binaries are in release_build/"
ls -la release_build/*/