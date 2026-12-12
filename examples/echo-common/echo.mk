# What the two echo examples' Makefiles share: building the example's
# programs, running each on the two samples, and making its index.html.
# An example's Makefile sets EXAMPLE, its name (echo-tree), then includes
# this.
#
#   make            build every program and run it on both samples,
#                   ../echo-common/samples/echo-sample.ytcs and .xtcs:
#                   each writes its echo, and fails if the echo differs
#                   from the sample; then check that every program's echo
#                   of a sample is the same
#   make build      build every program
#   make html       make index.html from README.md
#   make clean      remove what make wrote (keeps index.html)
#
# What is built and written goes in cargo's target directory, under
# echo-examples/$(EXAMPLE), so that nothing is left in the source tree.

# The head every page pandoc makes carries, PANDOC_HEAD: see pandoc.mk.
include $(dir $(lastword $(MAKEFILE_LIST)))../../pandoc.mk

# The repository's root, where cargo is run and the examples' paths start.
ROOT := ../..
CARGO ?= cargo
PYTHON ?= python3
CC ?= gcc
CXX ?= g++
COMMON := ../echo-common
SAMPLES := $(COMMON)/samples/echo-sample.ytcs \
	$(COMMON)/samples/echo-sample.xtcs

# Where cargo puts its debug build, as an absolute path, and where this
# example's programs and echoes go in it.
TARGET_DIR = $(or $(CARGO_TARGET_DIR),target)
DEBUG_DIR = $(strip $(if $(filter /%,$(TARGET_DIR)),$(TARGET_DIR), \
	$(abspath $(ROOT)/$(TARGET_DIR))))/debug
OUT = $(DEBUG_DIR)/echo-examples/$(EXAMPLE)
RUST_PROGRAM = $(DEBUG_DIR)/$(EXAMPLE)

# The C program, built as C and as C++, and the C++ program, which uses
# what only C++ can: $(EXAMPLE)-c, $(EXAMPLE)-c-as-c++ and $(EXAMPLE)-c++.
C_MAIN := c/main.c
CXX_MAIN := c++/main.cpp
C_PROGRAMS = $(OUT)/$(EXAMPLE)-c $(OUT)/$(EXAMPLE)-c-as-c++ \
	$(OUT)/$(EXAMPLE)-c++
LIBRARY = $(DEBUG_DIR)/libtcsmoc_c.a
C_FLAGS = -Wall -Wextra -Werror -pedantic -I$(COMMON)/c \
	-I$(ROOT)/tcsmoc-c/include
C_LIBS = $(LIBRARY) -lpthread -ldl -lm

# The Python program finds the tcsprotocol package, and the echo code it
# shares.
PYTHON_PATH = $(abspath $(ROOT)/python):$(abspath $(COMMON)/python)

.PHONY: all
all: run

# The Rust program, and libtcsmoc-c, which the C and Python programs read
# through: cargo knows when they are out of date.
.PHONY: rust
rust:
	cd $(ROOT) && $(CARGO) build --quiet -p $(EXAMPLE) -p tcsmoc-c

# The same source built as C and as C++, as is the echo code it shares.
$(OUT)/$(EXAMPLE)-c: $(C_MAIN) $(COMMON)/c/echo.c $(COMMON)/c/echo.h \
		$(LIBRARY)
	@mkdir -p $(@D)
	$(CC) -std=c11 $(C_FLAGS) $(C_MAIN) $(COMMON)/c/echo.c $(C_LIBS) -o $@

$(OUT)/$(EXAMPLE)-c-as-c++: $(C_MAIN) $(COMMON)/c/echo.c \
		$(COMMON)/c/echo.h $(LIBRARY)
	@mkdir -p $(@D)
	$(CXX) -std=c++17 $(C_FLAGS) -x c++ $(C_MAIN) $(COMMON)/c/echo.c \
		-x none $(C_LIBS) -o $@

# The C++ program, with the echo code it shares, built as C++.
$(OUT)/$(EXAMPLE)-c++: $(CXX_MAIN) $(COMMON)/c/echo.c $(COMMON)/c/echo.h \
		$(LIBRARY)
	@mkdir -p $(@D)
	$(CXX) -std=c++17 $(C_FLAGS) $(CXX_MAIN) -x c++ $(COMMON)/c/echo.c \
		-x none $(C_LIBS) -o $@

# Made by the rust target, which comes first.
$(LIBRARY): rust

.PHONY: build
build: rust $(C_PROGRAMS)

# Each program compares its echo with the sample itself, and exits with
# status 1, saying where they first differ, if they do not match. Every
# language's echo of a sample must be the same, too.
.PHONY: run
run: build
	@mkdir -p $(OUT)
	set -e; for sample in $(SAMPLES); do \
		name=$${sample##*/}; \
		$(RUST_PROGRAM) $$sample > $(OUT)/rust-$$name; \
		for program in $(C_PROGRAMS); do \
			$$program $$sample > $(OUT)/c-$$name; \
			cmp $(OUT)/rust-$$name $(OUT)/c-$$name; \
		done; \
		PYTHONPATH=$(PYTHON_PATH) $(PYTHON) python/main.py $$sample \
			> $(OUT)/python-$$name; \
		cmp $(OUT)/rust-$$name $(OUT)/python-$$name; \
	done
	@echo "$(EXAMPLE): every program's echo matches both samples"

# The page, which make html-check at the top makes again here.
.PHONY: html
html: index.html

# index.html, with the TCS pages' head (see pandoc.mk), made from
# README.md, its first heading made the page's title.
index.html: README.md $(PANDOC_HEAD)
	pandoc --standalone --shift-heading-level-by=-1 \
		--include-in-header=$(PANDOC_HEAD) \
		--metadata pagetitle=$(EXAMPLE) \
		README.md -o index.html

.PHONY: clean
clean:
	rm -f $(C_PROGRAMS)
	rm -f $(foreach s,$(notdir $(SAMPLES)), \
		$(OUT)/rust-$(s) $(OUT)/c-$(s) $(OUT)/python-$(s))
