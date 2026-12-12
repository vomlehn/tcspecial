# Makefile for the Python packages' README
#
# pip builds the packages themselves, from pyproject.toml: see README.md.
# This builds only the page.

# The head every page pandoc makes carries, PANDOC_HEAD: see pandoc.mk.
include ../pandoc.mk

.PHONY: all
all:	docs

# Display help
.PHONY: help
help:
	@echo "Makefile for the Python packages' README"
	@echo ""
	@echo "Usage:"
	@echo "  make index.html     - Build index.html from README.md"
	@echo "  make clean           - Remove index.html"

.PHONY: docs
docs: index.html

# A page of its own, so pandoc's --standalone: it carries its own head and
# styling, and reads the same wherever it is copied to. README.md's first
# heading is made the page's title, with a table of contents under it.
index.html: README.md $(PANDOC_HEAD)
	pandoc --standalone --shift-heading-level-by=-1 --toc --toc-depth=3 \
		--include-in-header=$(PANDOC_HEAD) \
		--metadata toc-title="Table of Contents" \
		--metadata pagetitle="tcspecial Python" README.md -o index.html

.PHONY: clean
clean:
	rm -f index.html
