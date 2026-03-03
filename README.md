# RoboLab Bot Template

## Setup

### Install `rustup` with your package manager.

```sh
# debian based (e.g. Debian, Ubuntu, Linux Mint)
apt install rustup
# arch based (e.g. Archlinux)
pacman -S rustup
# rpm based distro (e.g. fedora)
dnf install rustup
# macos & https://brew.sh/
brew install rustup
# windows & powershell
winget install rustlang.rustup
```

If `rustup` is not available in your package manager, consult the [rustup] website.

### Install `zig` with your package manager.

```sh
# arch based (e.g. Archlinux)
pacman -S zig
# rpm based distro (e.g. fedora)
dnf install zig
# macos
brew install zig
# windows & powershell
winget install zig.zig
```

If `zig` is not available in your package manager, use `pipx`/`uv tool` or ask your tutor for help with [zig.guide].

### Setup your Rust toolchain.

```sh
# linux & macOS
rustup install stable
# windows
rustup install stable-gnu
```

### Install `just`

`just` is a command runner providing CLI short cuts for you.

```sh
cargo install --locked just
```

See the [just project] for other installation options.

### Install helpers for cross compilation

```sh
just setup
```

### Build the project

```sh
# for the bot
just build-bot
# for your local architecture
just build-local
```

### Run your tests

```sh
just test
```

## Deploying to your Bot

### Setup ssh & ssh-agent

See robolab docs.

### Building and pushing your code to your Bot

```sh
just deploy
```

[zig.guide]: https://zig.guide/getting-started/installation
[rustup]: https://rustup.rs
[just project]: https://github.com/casey/just#packages
