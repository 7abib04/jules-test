# Use an official Rust image to get the Rust toolchain (rustc, cargo).
FROM rust:latest

# Set the working directory inside the container. This should match the target of the volume mount in the run command.
WORKDIR /app

# The default command will be a bash shell, allowing interactive use for compiling and running the player.
CMD ["/bin/bash"]
