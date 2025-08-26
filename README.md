# Filler Game - Rust Player

This project contains a Rust-based player for the Filler game. The player uses a heatmap-based algorithm to strategically place pieces on the board.

## How to Run This Project

### Easy Mode: Use the Automation Script

The easiest way to run the game is to use the provided PowerShell script, `run_game.ps1`. This script handles all the steps automatically: building the Docker image, compiling the code, and starting the game.

**--> How to Run the Script**

Open your **PowerShell** terminal in the project's root directory and run the following command:

```powershell
.\run_game.ps1
```

**--> Important Note: PowerShell Execution Policy**

For security reasons, Windows often prevents you from running local PowerShell scripts by default. If you run the command above and see an error message like `...run_game.ps1 cannot be loaded because running scripts is disabled on this system...`, you will need to change the execution policy for your current PowerShell session.

To do this, run the following command in PowerShell first, and **then** try running the script again:

```powershell
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope Process
```

This command allows you to run local scripts for the current PowerShell session only. If you close and reopen PowerShell, you may need to run it again.

---

### Manual Installation Steps

If you prefer to run the commands manually, follow these steps in your **PowerShell** terminal.

**1. Build the Docker Image**

This command packages the Rust environment.
```powershell
docker build -t filler .
```

**2. Start the Container and Compile the Code**

We use a reliable two-step process to get your code into the container and compile it.

*   **Start a container in the background:**
    ```powershell
    docker run -it -d --name filler-container filler
    ```
    *(Note: If you need to re-run this, you may need to remove the old container first with `docker rm -f filler-container`.)*

*   **Copy your project files into the container:**
    ```powershell
    docker cp . filler-container:/app
    ```

*   **Access the container's shell:**
    ```powershell
    docker exec -it filler-container /bin/bash
    ```

*   **Build the Rust code:**
    Your terminal prompt will change to `root@...:/app#`. You are inside the container. Now, compile the player.
    ```bash
    # This command is run inside the Docker container
    cargo build --release
    ```

**3. Run the Game**

Now that your player is compiled, you can run it against the game engine's bots.

*   **Example command (run inside the container):**
    ```bash
    ./game_engine -f maps/map01 -p1 ./target/release/hmansoor -p2 robots/bender
    ```
