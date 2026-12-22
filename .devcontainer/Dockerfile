FROM mcr.microsoft.com/devcontainers/rust:2-1-trixie

COPY apt-packages.in /tmp/apt.in
RUN apt update && \
  grep -vE '^\s*#' /tmp/apt.in | xargs apt install --no-install-recommends -y && \
  rm -rf /var/lib/apt/lists/* && apt-get clean -y && rm /tmp/apt.in && \
  sed -i -e 's/# en_US.UTF-8 UTF-8/en_US.UTF-8 UTF-8/' /etc/locale.gen && \
  locale-gen

USER vscode
RUN mkdir -p /home/vscode/.claude && \
  curl -fsSL https://claude.ai/install.sh | bash
ENV PATH="/home/vscode/.local/bin:${PATH}" \
    CLAUDE_CONFIG_DIR="/home/vscode/.claude"
USER root