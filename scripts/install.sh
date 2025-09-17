#!/bin/bash
# Install required system packages and build the Rust server

# Exit immediately if a command exits with a non-zero status
set -e

# Update the system
sudo yum update -y

# Install Rust if not already installed
if ! command -v cargo &> /dev/null
then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
fi

# Navigate to the hello-world server project
cd /home/ec2-user/bearbytes/server/hello-world

# Build the server
cargo build --release
