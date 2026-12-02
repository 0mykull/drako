# Base image (Default: Debian)
ARG BASE_IMAGE=debian:stable-slim
FROM $BASE_IMAGE AS builder

# Set working directory
WORKDIR /app

# Copy project files
COPY . .

# Install dependencies based on the selected stack
ARG STACK=node
RUN case "$STACK" in \
        node) apt update && apt install -y curl && curl -fsSL https://deb.nodesource.com/setup_lts.x | bash - && apt install -y nodejs ;; \
        python) apt update && apt install -y python3 python3-pip ;; \
        rust) apt update && apt install -y curl && curl https://sh.rustup.rs -sSf | sh -s -- -y ;; \
        go) apt update && apt install -y golang ;; \
        deno) curl -fsSL https://deno.land/install.sh | sh ;; \
        *) echo "No valid stack specified"; exit 1 ;; \
    esac

# Expose port (Modify as needed)
EXPOSE 3000

# Command to run the application (Modify based on project type)
CMD ["echo", "Container is running, customize CMD as needed!"]
