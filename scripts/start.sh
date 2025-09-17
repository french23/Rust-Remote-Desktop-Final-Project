#!/bin/bash
# Start the Rust server application

# Exit immediately if a command exits with a non-zero status
set -e

# Navigate to the hello-world server project
cd /home/ec2-user/bearbytes/server/hello-world

# Run the server in the background
nohup cargo run --release > server.log 2>&1 &
