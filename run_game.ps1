# This script automates the entire process of building the Docker image,
# compiling the code, and running the Filler game.

# Stop the script if any command fails
$ErrorActionPreference = "Stop"

# --- Configuration ---
$IMAGE_NAME = "filler"
$CONTAINER_NAME = "filler-container"

# --- Script Steps ---

Write-Host "--> Step 1: Building the Docker image (`$IMAGE_NAME`)..." -ForegroundColor Green
docker build -t $IMAGE_NAME .

Write-Host "--> Step 2: Cleaning up any old containers..." -ForegroundColor Green
# The -f flag forces the removal of a running container.
# We ignore errors in case the container doesn't exist.
docker rm -f $CONTAINER_NAME -ErrorAction SilentlyContinue

Write-Host "--> Step 3: Starting a new container (`$CONTAINER_NAME`)..." -ForegroundColor Green
docker run -it -d --name $CONTAINER_NAME $IMAGE_NAME

Write-Host "--> Step 4: Copying project files into the container..." -ForegroundColor Green
docker cp . "$($CONTAINER_NAME):/app"

Write-Host "--> Step 5: Compiling your Rust player (this may take a moment)..." -ForegroundColor Green
# We execute the build command inside the running container.
# The `-c` flag tells bash to execute the following string as a command.
docker exec -it $CONTAINER_NAME /bin/bash -c "cargo build --release"

Write-Host "--> Step 6: Running the game!" -ForegroundColor Green
Write-Host "Your player (hmansoor) vs. bender on map01"
Write-Host "----------------------------------------------------"

# Execute the game engine command in the foreground to see the output.
docker exec -it $CONTAINER_NAME /bin/bash -c "./game_engine -f maps/map01 -p1 ./target/release/hmansoor -p2 robots/bender"

Write-Host "----------------------------------------------------"
Write-Host "Game finished." -ForegroundColor Green
