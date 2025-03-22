# if mac
if [[ "$OSTYPE" == "darwin"* ]]; then
    echo "Building for macOS"
    ./bin/install_mac_build_deps.sh
else
    echo "Building for Linux"
    ./bin/install_build_deps.sh
fi

export RUSTFLAGS="-C link-arg=-fuse-ld=lld -A warnings"; cargo build --profile ci "$@"