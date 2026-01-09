# Universal Makefile for Rust clipboard library
PROFILE ?= release
LIBNAME = clipboard

UNAME_S := $(shell uname -s)
OS_S := $(shell uname -o 2>/dev/null || echo Unknown)

# Defaults
LIBEXT = so
INSTALL_DIR = /usr/local/lib
TARGET =
CARGO_FLAGS =

# ---- OS detection ----

ifeq ($(UNAME_S),Linux)
    LIBEXT = so
    ifneq ("$(wildcard /usr/lib64)","")
        INSTALL_DIR = /usr/lib64
    else
        INSTALL_DIR = /usr/lib
    endif
endif

ifeq ($(OS_S),GNU)
    # GNU Hurd
    LIBEXT = so
    INSTALL_DIR = /usr/lib
endif

ifeq ($(findstring kfreebsd,$(UNAME_S)),kfreebsd)
    LIBEXT = so
    INSTALL_DIR = /usr/lib
endif

ifeq ($(UNAME_S),Darwin)
    LIBEXT = dylib
    INSTALL_DIR = /usr/local/lib
endif

ifeq ($(UNAME_S),FreeBSD)
    LIBEXT = so
    INSTALL_DIR = /usr/local/lib
endif

ifeq ($(UNAME_S),NetBSD)
    LIBEXT = so
    INSTALL_DIR = /usr/pkg/lib
endif

ifeq ($(UNAME_S),OpenBSD)
    LIBEXT = so
    INSTALL_DIR = /usr/local/lib
endif

ifeq ($(OS),Windows_NT)
    LIBEXT = dll
    TARGET = --target x86_64-pc-windows-msvc
    INSTALL_DIR = C:/clipboard
endif

# ---- Build paths ----

OUTDIR = target/$(PROFILE)
LIBPATH = $(OUTDIR)/lib$(LIBNAME).$(LIBEXT)

ifeq ($(PROFILE),release)
    CARGO_FLAGS += --release
endif

.PHONY: all build install clean

all: build

build:
	cargo build $(TARGET) $(CARGO_FLAGS)

install: build
	@echo "Installing to $(INSTALL_DIR)"
	mkdir -p $(INSTALL_DIR)
	cp $(LIBPATH) $(INSTALL_DIR)/

clean:
	cargo clean

