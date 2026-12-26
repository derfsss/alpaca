# Alpaca's runtime and its test programs. Runs inside walkero/amigagccondocker:os4-gcc15-3.7.0.
CC      := ppc-amigaos-gcc
VERSION ?= 1.1
DATE    ?= 26.12.2026
B       := ../build/runtime
XZ      := ../third_party/xz-embedded
LUA     := ../third_party/lua
CFLAGS  := -mcrt=newlib -O2 -g -Wall -Wextra -Wno-pointer-sign -fstack-protector-strong \
           -DVERSION='"$(VERSION)"' -DDATE='"$(DATE)"' -DXZ_DEC_POWERPC -I$(XZ)
SRC     := src/main.c src/package.c src/unpack.c src/sha256.c $(wildcard $(XZ)/*.c)
LUASRC  := $(filter-out $(LUA)/lua.c,$(wildcard $(LUA)/*.c))

all: $(B)/alpaca-runtime $(B)/luatest
$(B)/alpaca-runtime: $(SRC) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) $(SRC) -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
$(B)/luatest: tests/luatest.c $(LUASRC) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -I$(LUA) tests/luatest.c $(LUASRC) -o $@.debug -lm
	ppc-amigaos-strip -o $@ $@.debug
