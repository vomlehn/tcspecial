# Makefile for the tcs-sim crate's pages: its README, and the tables of the
# devices it simulates
#
# Cargo builds the crate itself, from the repository's root: see README.md.
# This builds only the pages.

# The head every page pandoc makes carries, PANDOC_HEAD: see pandoc.mk.
include ../pandoc.mk

.PHONY: all
all:	docs

# Display help
.PHONY: help
help:
	@echo "Makefile for the tcs-sim pages"
	@echo ""
	@echo "Usage:"
	@echo "  make index.html     - Build index.html from README.md"
	@echo "  make devices.html   - Build devices.html from devices.md"
	@echo "  make clean           - Remove both"

.PHONY: docs
docs: index.html devices.html

# A page of its own, so pandoc's --standalone: it carries its own head and
# styling, and reads the same wherever it is copied to. README.md's first
# heading is made the page's title, with a table of contents under it.
index.html: README.md $(PANDOC_HEAD)
	pandoc --standalone --shift-heading-level-by=-1 --toc --toc-depth=3 \
		--include-in-header=$(PANDOC_HEAD) \
		--metadata toc-title="Table of Contents" \
		--metadata pagetitle=tcs-sim README.md -o index.html

# The same for the tables of the devices tcs-sim simulates, which
# tests/devices.rs writes from tcsprotocol's list of parts.
devices.html: devices.md $(PANDOC_HEAD)
	pandoc --standalone --shift-heading-level-by=-1 --toc --toc-depth=3 \
		--include-in-header=$(PANDOC_HEAD) \
		--metadata toc-title="Table of Contents" \
		--metadata pagetitle="The devices tcs-sim simulates" \
		devices.md -o devices.html

.PHONY: clean
clean:
	rm -f index.html devices.html
