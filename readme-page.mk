# The whole Makefile of a directory that builds only its README's page,
# index.html: a crate's or the Python packages', whose code cargo or pip
# builds from elsewhere. Such a Makefile states PAGE_TITLE, the page's
# title, and includes this.

# Where this file is, taken before another include changes the list.
README_PAGE_DIR := $(dir $(lastword $(MAKEFILE_LIST)))
include $(README_PAGE_DIR)pandoc.mk

.PHONY: all
all:	docs

# Display help
.PHONY: help
help:
	@echo "Makefile for $(PAGE_TITLE)'s README page"
	@echo ""
	@echo "Usage:"
	@echo "  make index.html     - Build index.html from README.md"
	@echo "  make clean           - Remove index.html"

.PHONY: docs
docs: index.html

index.html: README.md $(PANDOC_HEAD)
	$(call pandoc_page,$(PAGE_TITLE))

.PHONY: clean
clean:
	rm -f index.html
