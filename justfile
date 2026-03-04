# To install `just`, see
# https://github.com/casey/just#packages

set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

import 'config.just'

_bot_target := ROBOLAB_BOT_TARGET

# enforce using *-pc-windows-gnu by default on windows
_host_target := if os_family() == "windows" {
    arch() + '-pc-windows-gnu'
} else {
    `rustc --print host-tuple`
}

# we need to filter out self-contained musl libc files
# to avoid linking with duplicate symbols (like _start)
export CARGO_TARGET_ARMV5TE_UNKNOWN_LINUX_MUSLEABI_LINKER := if os_family() == "windows" {
    absolute_path('.cargo/bin/zcc-static-arm926ej_s.bat')
} else {
    absolute_path('.cargo/bin/zcc-static-arm926ej_s.sh')
}

# a private default (first in file) recipe to list all recipes
_default:
    @just -l

# install helpers for cross compiling the project
setup:
    rustup update
    @just _setup
    rustup target add {{ _bot_target }}

[unix]
_setup:
    rustup override set stable
    rustup toolchain install stable
    sh -c 'f=$(type cargo-zigbuild)' || cargo install --locked cargo-zigbuild
    sh -c 'f=$(type cargo-nextest)' || cargo install --locked cargo-nextest

[windows]
_setup:
    rustup override set stable-gnu
    rustup toolchain install stable-gnu
    if (-not (Get-Command cargo-zigbuild -ErrorAction SilentlyContinue)) { \
        cargo install --locked cargo-zigbuild \
    }
    if (-not (Get-Command cargo-nextest -ErrorAction SilentlyContinue)) { \
        cargo install --locked cargo-nextest \
    }

# build the project for local and bot architecture
[group('building')]
build-full: build-local build-bot

# build the artifacts for your bot in release mode
[group('building')]
build-bot:
    cargo zigbuild --target {{ _bot_target }} --release

# build against host architecture without cross compilation
[group('building')]
build-local:
    cargo-zigbuild zigbuild --target {{ _host_target }}

# build against host architecture without cross compilation
[group('building')]
build-local-communication:
    cargo-zigbuild zigbuild --target {{ _host_target }} --package communication

# build against host architecture without cross compilation
[group('building')]
build-local-movement:
    cargo-zigbuild zigbuild --target {{ _host_target }} --package movement

# build against host architecture without cross compilation
[group('building')]
build-local-planet:
    cargo-zigbuild zigbuild --target {{ _host_target }} --package planet

# run the clippy linter
[group('house-keeping')]
clippy:
    cargo-zigbuild clippy --target {{ _host_target }}

# format your code
[group('house-keeping')]
fmt:
    cargo fmt

# run the tests
[group('house-keeping')]
test:
    cargo-zigbuild nextest run --target {{ _host_target }}

# test communication crate
[group('house-keeping')]
test-local-communication:
    cargo-zigbuild nextest run --target {{ _host_target }} --package communication

# test movement crate
[group('house-keeping')]
test-local-movement:
    cargo-zigbuild nextest run --target {{ _host_target }} --package movement

# test planet crate
[group('house-keeping')]
test-local-planet:
    cargo-zigbuild nextest run --target {{ _host_target }} --package planet

# build & deploy your code to the robot
[group('robot')]
deploy: build-bot kill
    scp target/{{ _bot_target }}/release/bot robot@{{ ROBOT_IP }}:
    ssh -tt robot@{{ ROBOT_IP }} ./bot

# kill the running bot
[group('robot')]
kill:
    -ssh robot@{{ ROBOT_IP }} robolab-kill

# delete all logs on the robot
[group('robot')]
clean-logs:
    ssh robot@{{ ROBOT_IP }} 'bash -c "rm logs/* -f"'

# attach & follow the log of the current run
[group('robot')]
logcat:
    ssh robot@{{ ROBOT_IP }} "tail -f logs/latest.log"

# copy all logs from the robot
[group('robot')]
sync-logs:
    scp -r robot@{{ ROBOT_IP }}:logs .

# reload the modbrick kernel module
[group('robot')]
modbrick-reload:
    ssh robot@{{ ROBOT_IP }} "sudo modbrick-reload"
