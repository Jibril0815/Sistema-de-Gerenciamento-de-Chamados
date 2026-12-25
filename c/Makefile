CC = gcc
CFLAGS ?= -std=c11 -Wall -Wextra -Wpedantic -O2
CPPFLAGS ?= -Iinclude
LDFLAGS ?=
LDLIBS ?=

BUILD_DIR := build
APP := $(BUILD_DIR)/chamados
TEST_BIN := $(BUILD_DIR)/testes
BENCH_BIN := $(BUILD_DIR)/benchmark
BENCH_SOURCE := ../benchmarks/c/benchmark.c
LIB_SOURCES := $(filter-out src/main.c src/interface.c,$(wildcard src/*.c))
APP_SOURCES := $(wildcard src/*.c)
TEST_SOURCE := tests/testes.c

.PHONY: all test debug bench clean

all: $(APP)

$(BUILD_DIR):
	mkdir -p $(BUILD_DIR)

$(APP): $(APP_SOURCES) | $(BUILD_DIR)
	$(CC) $(CPPFLAGS) $(CFLAGS) $(LDFLAGS) -o $@ $(APP_SOURCES) $(LDLIBS)

$(TEST_BIN): $(TEST_SOURCE) $(LIB_SOURCES) | $(BUILD_DIR)
	$(CC) $(CPPFLAGS) $(CFLAGS) $(LDFLAGS) -o $@ $(TEST_SOURCE) $(LIB_SOURCES) $(LDLIBS)

test: $(TEST_BIN)
	./$(TEST_BIN)

$(BENCH_BIN): $(BENCH_SOURCE) $(LIB_SOURCES) | $(BUILD_DIR)
	$(CC) $(CPPFLAGS) $(CFLAGS) $(LDFLAGS) -o $@ $(BENCH_SOURCE) $(LIB_SOURCES) $(LDLIBS)

bench: $(BENCH_BIN)

debug:
	$(MAKE) clean
	$(MAKE) CFLAGS="-std=c11 -Wall -Wextra -Wpedantic -O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer" LDFLAGS="-fsanitize=address,undefined" all test

clean:
	rm -rf $(BUILD_DIR)
