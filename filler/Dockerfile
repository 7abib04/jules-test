# Use an official Rust image to get the Rust toolchain (rustc, cargo).
FROM rust:latest

# Set the working directory inside the container.
WORKDIR /filler

# The project instructions specify that the user will compile and run their code
# inside the container after mounting their solution directory.
# Therefore, the primary purpose of this Dockerfile is to provide the build environment.
# The default command will be a bash shell, allowing interactive use.
CMD ["/bin/bash"]
