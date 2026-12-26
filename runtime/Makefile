# Alpaca's runtime and its test programs. Runs inside walkero/amigagccondocker:os4-gcc15-3.7.0.
CC      := ppc-amigaos-gcc
VERSION ?= 1.1
DATE    ?= 26.12.2026
B       := ../build/runtime
XZ      := ../third_party/xz-embedded
LUA     := ../third_party/lua
CFLAGS  := -mcrt=newlib -O2 -g -Wall -Wextra -Wno-pointer-sign -Wno-discarded-qualifiers -fstack-protector-strong \
           -DVERSION='"$(VERSION)"' -DDATE='"$(DATE)"' -DXZ_DEC_POWERPC -I$(XZ) -I$(LUA)
SRC     := $(wildcard src/*.c) $(wildcard $(XZ)/*.c)
LUASRC  := $(filter-out $(LUA)/lua.c,$(wildcard $(LUA)/*.c))

# Lua is the same for every runtime, so it is compiled once.
LIBLUA  := $(B)/liblua.a

all: $(B)/alpaca-runtime $(B)/alpaca-runtime-test $(B)/alpaca-runtime-test2 $(B)/alpaca-runtime-noflush $(B)/luatest $(B)/treesum
$(B)/alpaca-runtime: $(SRC) $(LIBLUA) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) $(SRC) $(LIBLUA) -o $@.debug -lauto -lm
	ppc-amigaos-strip -o $@ $@.debug
# The same with places where tests can make it fail, crash or wait. Never shipped.
$(B)/alpaca-runtime-test: $(SRC) $(LIBLUA) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -DALPACA_TEST $(SRC) $(LIBLUA) -o $@.debug -lauto -lm
	ppc-amigaos-strip -o $@ $@.debug
# A newer one, to test that it replaces the shared copy, and one that doesn't save to the disk, which the power cut test must notice.
$(B)/alpaca-runtime-test2: $(SRC) $(LIBLUA) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -UVERSION -DVERSION='"1.2"' -DALPACA_TEST $(SRC) $(LIBLUA) -o $@.debug -lauto -lm
	ppc-amigaos-strip -o $@ $@.debug
$(B)/alpaca-runtime-noflush: $(SRC) $(LIBLUA) $(wildcard src/*.h) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -UVERSION -DVERSION='"1.2"' -DALPACA_TEST -DALPACA_NO_FLUSH $(SRC) $(LIBLUA) -o $@.debug -lauto -lm
	ppc-amigaos-strip -o $@ $@.debug
$(B)/lua/%.o: $(LUA)/%.c Makefile
	@mkdir -p $(B)/lua
	$(CC) $(CFLAGS) -c $< -o $@
$(LIBLUA): $(patsubst $(LUA)/%.c,$(B)/lua/%.o,$(LUASRC))
	rm -f $@
	ppc-amigaos-ar rcs $@ $^
$(B)/luatest: tests/luatest.c $(LIBLUA) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) tests/luatest.c $(LIBLUA) -o $@.debug -lm
	ppc-amigaos-strip -o $@ $@.debug
$(B)/treesum: tests/treesum.c src/util.c src/sha256.c src/util.h Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) tests/treesum.c src/util.c src/sha256.c -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
