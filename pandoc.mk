# What every page pandoc makes in this tree is given in its head, for
# each Makefile with a pandoc rule to include and add to that rule as
# --include-in-header=$(PANDOC_HEAD), and as a prerequisite, so that a
# page is made again when the head changes.
#
# The head is tcs-helpers' pages/pandoc-head.html, which the TCS projects
# share: it top-aligns table cells, as the pages docutils makes already
# do, where pandoc's own styles leave them to the browser, which centres
# them. tcs-helpers is the checkout the top Makefile uses: beside this
# tree, unless TCS_HELPERS names another.

# Where this tree and what sits beside it are: see beside.mk.
include $(dir $(lastword $(MAKEFILE_LIST)))beside.mk
TCS_HELPERS ?= $(BESIDE)/tcs-helpers
PANDOC_HEAD = $(TCS_HELPERS)/pages/pandoc-head.html
