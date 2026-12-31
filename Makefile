# rInstaller build & packaging Makefile

MANIFEST ?= rinstaller.toml
OUT_DIR ?= dist-rinstaller
TARGET ?=
SIGNING_KEY ?=
RELEASE_NOTES ?=

CARGO ?= cargo
TARGET_DIR := target/release

ifeq ($(OS),Windows_NT)
  EXE := .exe
else
  EXE :=
endif

RPACK := $(TARGET_DIR)/rpack$(EXE)
STUB := $(TARGET_DIR)/rinstaller-stub$(EXE)
CONTROL := $(TARGET_DIR)/rinstaller-control$(EXE)

BUILD_ARGS := --manifest "$(MANIFEST)" --out-dir "$(OUT_DIR)" --stub "$(STUB)" --control "$(CONTROL)"
ifneq ($(strip $(TARGET)),)
  BUILD_ARGS += --target "$(TARGET)"
endif
ifneq ($(strip $(SIGNING_KEY)),)
  BUILD_ARGS += --signing-key "$(SIGNING_KEY)"
endif
ifneq ($(strip $(RELEASE_NOTES)),)
  BUILD_ARGS += --release-notes "$(RELEASE_NOTES)"
endif

.PHONY: help build build-cli test init keygen package clean

help:
	@echo "rInstaller Makefile targets:"
	@echo "  make build                     Build rpack, rinstaller-stub (GUI), and rinstaller-control (GUI)"
	@echo "  make build-cli                 Build headless CLI-only binaries (no GUI)"
	@echo "  make test                      Run workspace tests"
	@echo "  make init                      Create a starter rinstaller.toml"
	@echo "  make keygen                    Generate an Ed25519 signing keypair"
	@echo "  make package [MANIFEST=...]    Build toolchain and package app into OUT_DIR (default: dist-rinstaller)"
	@echo "  make clean                     Clean Cargo build artifacts"

build:
	$(CARGO) build --release -p rinstaller-packer
	$(CARGO) build --release -p rinstaller-stub -p rinstaller-control --features gui

build-cli:
	$(CARGO) build --release -p rinstaller-packer -p rinstaller-stub -p rinstaller-control

test:
	$(CARGO) test --workspace

init: build
	"$(RPACK)" init --output "$(MANIFEST)"

keygen: build
	"$(RPACK)" keygen

package: build
	"$(RPACK)" build $(BUILD_ARGS)

clean:
	$(CARGO) clean
