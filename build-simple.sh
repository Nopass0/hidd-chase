#!/bin/bash

echo "Creating release builds..."

# Clean previous builds
rm -rf release_build
mkdir -p release_build

# Try to build for current platform first
echo "Building for current platform (Linux)..."
cargo build --release 2>&1 | tee build.log

# Check if build succeeded
if [ -f "target/release/hidd" ]; then
    mkdir -p release_build/linux-x64
    cp target/release/hidd release_build/linux-x64/
    chmod +x release_build/linux-x64/hidd
    echo "Linux build successful!"
else
    echo "Linux build failed. Check build.log for details."
    echo "Required packages: libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev"
fi

# Try Windows cross-compilation if cross is available
if command -v cross &> /dev/null; then
    echo "Building for Windows..."
    cross build --release --target x86_64-pc-windows-msvc
    
    if [ -f "target/x86_64-pc-windows-msvc/release/hidd.exe" ]; then
        mkdir -p release_build/windows-x64
        cp target/x86_64-pc-windows-msvc/release/hidd.exe release_build/windows-x64/
        echo "Windows build successful!"
    else
        echo "Windows build failed."
    fi
else
    echo "Cross not found. Install with: cargo install cross"
fi

echo "Build process completed. Available binaries:"
find release_build -type f -name "hidd*" 2>/dev/null