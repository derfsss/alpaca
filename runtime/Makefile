# Alpaca's runtime and its test programs. Runs inside walkero/amigagccondocker:os4-gcc15-3.7.0.
CC      := ppc-amigaos-gcc
B       := ../build/runtime
# The minor number is that of the last commit that changed something in here, or of the next one if something isn't committed yet.
# So the runtime stays the same, byte for byte, when only the builder changes.
GIT     := git -c safe.directory='*'
FROM    := src tools Makefile ../third_party
CHANGED := $(shell $(GIT) status --porcelain -- $(FROM))
LAST    := $(if $(CHANGED),HEAD,$(shell $(GIT) log -1 --format=%h -- $(FROM)))
COUNT   := $(shell $(GIT) rev-list --count $(LAST))
VERSION ?= $(if $(COUNT),1.$(shell expr $(COUNT) + $(if $(CHANGED),1,0)),$(error The version is the number of commits, and git can't tell it here))
DATE    ?= $(if $(CHANGED),$(shell date +%-d.%-m.%Y),$(shell $(GIT) log -1 --format=%cd --date=format:%-d.%-m.%Y $(LAST)))
V       := $(B)/version
$(shell mkdir -p $(B); echo '$(VERSION)' | cmp -s - $(V) || echo '$(VERSION)' > $(V))
XZ      := ../third_party/xz-embedded
LUA     := ../third_party/lua
CFLAGS  := -mcrt=newlib -O2 -g -Wall -Wextra -Wno-pointer-sign -Wno-discarded-qualifiers -fstack-protector-strong \
           -DVERSION='"$(VERSION)"' -DDATE='"$(DATE)"' -DXZ_DEC_POWERPC -I$(XZ) -I$(LUA)
# _version.c has to be the first, see there.
SRC     := src/_version.c $(filter-out src/_version.c,$(wildcard src/*.c)) $(wildcard $(XZ)/*.c)
LUASRC  := $(filter-out $(LUA)/lua.c,$(wildcard $(LUA)/*.c))

# Lua is the same for every runtime, so it is compiled once.
LIBLUA  := $(B)/liblua.a

all: $(B)/alpaca-fetch $(B)/alpaca-runtime $(B)/alpaca-runtime-test $(B)/alpaca-runtime-test2 $(B)/alpaca-runtime-noflush $(B)/luatest $(B)/treesum $(B)/AlpacaTrace $(B)/opens $(B)/restartlib1 $(B)/uselib $(B)/waiter1
$(B)/alpaca-runtime: $(SRC) $(LIBLUA) $(wildcard src/*.h) Makefile $(V)
	@mkdir -p $(B)
	$(CC) $(CFLAGS) $(SRC) $(LIBLUA) -o $@.debug -lauto -lm
	ppc-amigaos-strip -o $@ $@.debug
	@! ppc-amigaos-nm $@.debug | grep -q ' _ctype_$$' || { echo "error: the C library's table is linked, see src/ctype.c"; rm $@; exit 1; }
# The same with places where tests can make it fail, crash or wait. Never shipped.
$(B)/alpaca-runtime-test: $(SRC) $(LIBLUA) $(wildcard src/*.h) Makefile $(V)
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -DALPACA_TEST $(SRC) $(LIBLUA) -o $@.debug -lauto -lm
	ppc-amigaos-strip -o $@ $@.debug
# A newer one, to test that it replaces the shared copy, and one that doesn't save to the disk, which the power cut test must notice.
$(B)/alpaca-runtime-test2: $(SRC) $(LIBLUA) $(wildcard src/*.h) Makefile $(V)
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -UVERSION -DVERSION='"1.99999"' -DALPACA_TEST $(SRC) $(LIBLUA) -o $@.debug -lauto -lm
	ppc-amigaos-strip -o $@ $@.debug
$(B)/alpaca-runtime-noflush: $(SRC) $(LIBLUA) $(wildcard src/*.h) Makefile $(V)
	@mkdir -p $(B)
	$(CC) $(CFLAGS) -UVERSION -DVERSION='"1.99999"' -DALPACA_TEST -DALPACA_NO_FLUSH $(SRC) $(LIBLUA) -o $@.debug -lauto -lm
	ppc-amigaos-strip -o $@ $@.debug
$(B)/lua/%.o: $(LUA)/%.c Makefile
	@mkdir -p $(B)/lua
	$(CC) $(CFLAGS) -c $< -o $@
$(LIBLUA): $(patsubst $(LUA)/%.c,$(B)/lua/%.o,$(LUASRC))
	rm -f $@
	ppc-amigaos-ar rcs $@ $^
$(B)/luatest: tests/luatest.c src/ctype.c $(LIBLUA) Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) tests/luatest.c src/ctype.c $(LIBLUA) -o $@.debug -lm
	ppc-amigaos-strip -o $@ $@.debug
$(B)/treesum: tests/treesum.c src/util.c src/sha256.c src/util.h Makefile
	@mkdir -p $(B)
	$(CC) $(CFLAGS) tests/treesum.c src/util.c src/sha256.c -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
# The downloader, for packages that have something to download. libcurl, OpenSSL and zlib are from the compiler's image.
SDK     := /opt/ppc-amigaos/ppc-amigaos/SDK/local
$(B)/alpaca-fetch: tools/fetch.c src/fetching.h Makefile $(V)
	@mkdir -p $(B)
	$(CC) $(filter-out -fstack-protector-strong,$(CFLAGS)) -I$(SDK)/common/include tools/fetch.c -o $@.debug -Wl,--gc-sections,-u,fetch_version -L$(SDK)/newlib/lib -lcurl -lssl -lcrypto -lz -lpthread
	ppc-amigaos-strip -o $@ $@.debug
# For developers: records which files a program opens. "alpaca tracer" writes it out.
$(B)/AlpacaTrace: tools/trace.c Makefile $(V)
	@mkdir -p $(B)
	$(CC) $(filter-out -fstack-protector-strong,$(CFLAGS)) tools/trace.c -o $@.debug -lauto
	ppc-amigaos-strip -o $@ $@.debug
# A program that opens known things, with a shared object it needs and one it loads itself.
$(B)/opens: tests/opens.c Makefile
	@mkdir -p $(B)
	echo 'int opens1(void) { return 1; }' > $(B)/opens1.c
	$(CC) -nostdlib -fPIC -shared -Wl,-soname,libopens1.so $(B)/opens1.c -o $(B)/libopens1.so
	$(CC) -nostdlib -fPIC -shared -Wl,-soname,libopens2.so $(B)/opens1.c -o $(B)/libopens2.so
	$(CC) -mcrt=newlib -O2 -Wall -Wno-pointer-sign -use-dynld -static-libgcc tests/opens.c -o $@ -L$(B) -Wl,--no-as-needed -lopens1 -Wl,--as-needed -lauto
$(B)/restartlib1: tests/restartlib.c Makefile
	@mkdir -p $(B)
	for v in 1 2 "3 -DMORE"; do $(CC) $(CFLAGS) -fno-stack-protector -nostartfiles -DV=$$v $< -o $(B)/restartlib$${v%% *} && ppc-amigaos-strip $(B)/restartlib$${v%% *} || exit 1; done
$(B)/uselib: tests/uselib.c Makefile
	$(CC) $(CFLAGS) $< -o $@ -lauto
$(B)/waiter1: tests/waiter.c Makefile
	for v in 1 2 3; do $(CC) -mcrt=newlib -O2 -Wall -DV='"'$$v'.0"' $< -o $(B)/waiter$$v -lauto && ppc-amigaos-strip $(B)/waiter$$v || exit 1; done
