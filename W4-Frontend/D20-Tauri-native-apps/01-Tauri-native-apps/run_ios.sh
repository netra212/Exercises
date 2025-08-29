#!/bin/bash

# Auto-boot iOS Simulator script
# This script ensures the simulator is running before deploying the app

SIMULATOR_ID="9C11341E-FEFD-4C68-AA8F-C842D23DC523"  # iPhone 16
SIMULATOR_NAME="iPhone 16"

echo "📱 Checking simulator status..."

# Check if simulator is booted
STATUS=$(xcrun simctl list devices | grep "$SIMULATOR_ID" | grep -o "Booted\|Shutdown")

if [ "$STATUS" = "Shutdown" ] || [ -z "$STATUS" ]; then
    echo "🔄 Simulator is shut down. Booting $SIMULATOR_NAME..."
    xcrun simctl boot "$SIMULATOR_ID"

    # Wait a moment for simulator to fully boot
    sleep 2

    echo "✅ Simulator booted successfully!"
else
    echo "✅ Simulator is already running"
fi

# Run the Tauri iOS dev command
echo "🚀 Starting Tauri iOS app..."

# Get the script directory and project root
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$SCRIPT_DIR"

# Ensure we're in the project root
cd "$PROJECT_ROOT"

echo "📂 Working directory: $(pwd)"

# Run from src-tauri directory
cd src-tauri && cargo tauri ios dev
