#!/bin/bash

# Script to generate Android signing key and build a signed APK for Debian-based systems
# Usage: ./build_android_apk.sh [app_name] [keystore_password] [key_alias] [key_password]

# Exit on error
set -e

# Function to check if a command exists
command_exists() {
  command -v "$1" >/dev/null 2>&1
}

# Function to install dependencies
install_dependencies() {
  echo "===== Installing Dependencies ====="
  
  # Install Gradle if not installed
  if ! command_exists gradle; then
    echo "Installing Gradle..."
    sudo apt-get install -y gradle
  fi

  # Install Capacitor Android platform if not installed
  if [ ! -d "node_modules/@capacitor/android" ]; then
    echo "Installing @capacitor/android..."
    npm install @capacitor/android
  fi
  
  echo "All dependencies installed successfully!"
}

# Run dependency installation
# install_dependencies
export ANDROID_SDK_ROOT="$HOME/Android/Sdk"

# Default values
export APP_NAME=${1:-"redgold"}
export KEYSTORE_PASSWORD=${2:-"redgold123"}
export KEY_ALIAS=${3:-"redgold"}
export KEY_PASSWORD=${4:-"$KEYSTORE_PASSWORD"}  # Use keystore password if key password not provided

# Directory setup
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"
export KEYSTORE_DIR="$SCRIPT_DIR/android/keystore"
export KEYSTORE_FILE="$KEYSTORE_DIR/$APP_NAME.keystore"

echo "===== Android APK Build Script ====="
echo "App Name: $APP_NAME"
echo "Keystore will be saved to: $KEYSTORE_FILE"

# Create keystore directory if it doesn't exist
mkdir -p "$KEYSTORE_DIR"

# Check if keystore already exists
if [ -f "$KEYSTORE_FILE" ]; then
  echo "Keystore already exists. Using existing keystore."
else
  echo "Generating new keystore..."
  # Generate a new keystore
  keytool -genkey -v \
    -keystore "$KEYSTORE_FILE" \
    -alias "$KEY_ALIAS" \
    -keyalg RSA \
    -keysize 2048 \
    -validity 10000 \
    -storepass "$KEYSTORE_PASSWORD" \
    -keypass "$KEY_PASSWORD" \
    -dname "CN=redgold.io, OU=Redgold, O=Redgold, L=Unknown, S=Unknown, C=US"
fi

# Build the Vue.js app
echo "Building Vue.js app..."
# npm run build || { echo "ERROR: Failed to build Vue.js app"; exit 1; }

# Install Capacitor CLI if not already installed
if ! command_exists cap; then
  echo "Installing Capacitor CLI globally..."
  npm install -g @capacitor/cli
fi

# Sync with Capacitor
echo "Syncing with Capacitor..."
npx cap sync android || {
  echo "ERROR: Failed to sync with Capacitor";
  echo "Installing @capacitor/android and trying again...";
  npm install @capacitor/android;
  npx cap sync android || { echo "ERROR: Still failed to sync with Capacitor"; exit 1; }
}

# Build the signed APK
echo "Building signed APK..."
npx cap build android \
  --keystorepath="$KEYSTORE_FILE" \
  --keystorepass="$KEYSTORE_PASSWORD" \
  --keystorealias="$KEY_ALIAS" \
  --keystorealiaspass="$KEY_PASSWORD" \
  || {
  
  echo "ERROR: Failed to build the APK with Capacitor CLI"
  echo "Trying alternative build method with Gradle directly..."
  
  # Try building with Gradle directly
  cd android
  ./gradlew assembleRelease \
    -Pandroid.injected.signing.store.file="$KEYSTORE_FILE" \
    -Pandroid.injected.signing.store.password="$KEYSTORE_PASSWORD" \
    -Pandroid.injected.signing.key.alias="$KEY_ALIAS" \
    -Pandroid.injected.signing.key.password="$KEY_PASSWORD" || {
    echo "ERROR: Both build methods failed. Check the error messages above for details."
    exit 1
  }
  cd ..
}

echo "Build process completed successfully!"
echo "The signed APK should be available in android/app/build/outputs/apk/release/"
echo ""
echo "You can install the APK on your device with:"
echo "adb install android/app/build/outputs/apk/release/app-release.apk"