# Alpaca's runtime and its test programs. Runs inside walkero/amigagccondocker:os4-gcc15-3.7.0.
CC      := ppc-amigaos-gcc
VERSION ?= 1.1
DATE    ?= 26.12.2026
B       := ../build/runtime
XZ      := ../third_party/xz-embedded
LUA     := ../third_party/lua
CFLAGS  := -mcrt=newlib -O2 -g -Wall -Wextra -Wno-pointer-sign -Wno-discarded-qualifiers -fstack-protector-strong \
           -DVERSION='"$(VERSION)"' -DDATE='"$(DATE)"' -DXZ_DEC_POWERPC -I$(XZ)
SRC     := $(wildcard src/*.c) $(wildcard $(XZ)/*.c)
LUASRC  := $(filter-out $(LUA)/lua.c,$(wildcard $(LUA)/*.c))

all: $(B)/alpaca-runtime $(B)/alpaca-runtime-test $(B)/alpaca-runtime-test2 $(B)/alpaca-runtime-noflush $(B)/luatest $(B)/treesum
$(B)/alpaca-runtime: $(SRC) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) $(SRC) -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
# The same with places where tests can make it fail, crash or wait. Never shipped.
$(B)/alpaca-runtime-test: $(SRC) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -DALPACA_TEST $(SRC) -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
# A newer one, to test that it replaces the shared copy, and one that doesn't save to the disk, which the power cut test must notice.
$(B)/alpaca-runtime-test2: $(SRC) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -UVERSION -DVERSION='"1.2"' -DALPACA_TEST $(SRC) -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
$(B)/alpaca-runtime-noflush: $(SRC) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -UVERSION -DVERSION='"1.2"' -DALPACA_TEST -DALPACA_NO_FLUSH $(SRC) -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
$(B)/luatest: tests/luatest.c $(LUASRC) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -I$(LUA) tests/luatest.c $(LUASRC) -o $@.debug -lm
	ppc-amigaos-strip -o $@ $@.debug
$(B)/treesum: tests/treesum.c src/util.c src/sha256.c src/util.h Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) tests/treesum.c src/util.c src/sha256.c -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
