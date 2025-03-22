brew install llvm@12 openssl@3

# Only add LLVM to PATH if it's not already there
if ! command -v llvm-config &> /dev/null; then
    echo 'export PATH="/usr/local/opt/llvm@12/bin:$PATH"' >> "$HOME/.bash_profile"
    echo 'export PATH="/usr/local/opt/llvm@12/bin:$PATH"' >> "$HOME/.zshrc"
fi

echo "$(llvm-config --version)"