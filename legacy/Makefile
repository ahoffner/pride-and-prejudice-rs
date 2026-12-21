# Makefile for the Longbourn edition (1813).
#
# Mr. Bennet's grandfather wrote this Makefile in 1771. It has been edited
# since, but only by people who were afraid of it.
#
#   make            build build/pride_and_prejudice
#   make run        print the novel
#   make check      compare --chapter 1 against the manuscript
#   make clean      remove build products (the estate itself is entailed)
#
# The text of the novel is bound into the binary at build time:
# gen_manuscript.sh reads ../tools/original/chapter_NN.txt and writes
# build/manuscript.h (one NUL-terminated byte array per chapter, as
# `xxd -i` would produce). No files are read at runtime.

CC       ?= cc
CFLAGS   ?= -O2 -Wall -Wextra -std=c99
ORIGINAL ?= ../tools/original
BUILD    ?= build
BIN       = $(BUILD)/pride_and_prejudice

.PHONY: all run check clean

all: $(BIN)

$(BUILD):
	mkdir -p $(BUILD)

$(BUILD)/manuscript.h: gen_manuscript.sh $(wildcard $(ORIGINAL)/chapter_*.txt) | $(BUILD)
	sh gen_manuscript.sh $(ORIGINAL) > $@.tmp
	mv $@.tmp $@

$(BIN): pride_and_prejudice.c $(BUILD)/manuscript.h
	$(CC) $(CFLAGS) -I$(BUILD) -o $@ pride_and_prejudice.c

run: $(BIN)
	./$(BIN)

# The binding must be faithful: chapter 1 as printed is the manuscript plus
# one newline (the newline is the printer's).
check: $(BIN)
	./$(BIN) --chapter 1 | head -c $$(wc -c < $(ORIGINAL)/chapter_01.txt) | cmp - $(ORIGINAL)/chapter_01.txt
	@echo "chapter 1: faithful to the 1813 manuscript"

clean:
	rm -rf $(BUILD)
