/* What does downloading need on an Amiga? A test for docs/DESIGN.md, not part of Alpaca.
   probe GET <address> <file> [insecure] [badhost] [seconds]     says each step and how long it took
   probe LIST <archive>        probe UNPACK <archive> <name in it> <file>
   Every library is opened by hand: with -lauto an installer wouldn't start on an Amiga without AmiSSL. */
#define __NOLIBBASE__
#define __NOGLOBALIFACE__
#define __USE_INLINE__
#undef __USE_INLINE__
#include <exec/exec.h>
#include <dos/dos.h>
#include <interfaces/exec.h>
#include <interfaces/dos.h>
#include <interfaces/bsdsocket.h>
#include <interfaces/amisslmaster.h>
#include <interfaces/amissl.h>
#include <interfaces/xadmaster.h>
#include <libraries/amisslmaster.h>
#include <libraries/xadmaster.h>
#include <amissl/tags.h>
#include <libraries/bsdsocket.h>
#include <netinet/in.h>
#include <netdb.h>
#include <sys/socket.h>
#include <sys/ioctl.h>
#include <sys/time.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern struct ExecIFace *IExec;
extern struct DOSIFace *IDOS;
static struct Library *sockets, *master, *ssl_base;
static struct SocketIFace *so;
static struct AmiSSLMasterIFace *ma;
static struct AmiSSLIFace *am;
static int seconds = 15;

static double now(void) { struct DateStamp d; IDOS->DateStamp(&d); return d.ds_Minute * 60.0 + d.ds_Tick / 50.0; }
static double began;
static void did(const char *what, long r) { printf("%6.2f s  %s: %ld\n", now() - began, what, r); fflush(stdout); }

static struct Interface *open_it(struct Library **l, const char *name, int version)
{
    *l = IExec->OpenLibrary(name, version);
    printf("%s: %s", name, *l ? "" : "not there\n");
    if (*l) printf("%d.%d\n", (*l)->lib_Version, (*l)->lib_Revision);
    return *l ? IExec->GetInterface(*l, "main", 1, NULL) : NULL;
}

/* Waits until the socket can be read or written. 1 ready, 0 too late, -1 Ctrl-C. */
static int wait_for(int s, int writing)
{
    double end = now() + seconds;
    while (now() < end) {
        fd_set set;
        struct timeval t = {0, 200000};
        ULONG signals = SIGBREAKF_CTRL_C;
        FD_ZERO(&set); FD_SET(s, &set);
        int n = so->WaitSelect(s + 1, writing ? NULL : &set, writing ? &set : NULL, NULL, &t, &signals);
        if (signals & SIGBREAKF_CTRL_C) return -1;
        if (n > 0) return 1;
        if (n < 0) return 0;
    }
    return 0;
}

static int dial(const char *host, int port)
{
    struct hostent *h = so->gethostbyname((STRPTR)host);
    did("name found", h != NULL);
    if (!h) { printf("  herrno/errno %ld\n", (long)so->Errno()); return -1; }
    struct sockaddr_in a = {0};
    a.sin_len = sizeof a; a.sin_family = AF_INET; a.sin_port = htons(port);
    memcpy(&a.sin_addr, h->h_addr, 4);
    int s = so->socket(AF_INET, SOCK_STREAM, 0);
    ULONG yes = 1;
    so->IoctlSocket(s, FIONBIO, &yes);
    int r = so->connect(s, (struct sockaddr *)&a, sizeof a), e = r ? so->Errno() : 0;
    did("connect returned", r);
    if (r && e != EINPROGRESS) { printf("  errno %d\n", e); so->CloseSocket(s); return -1; }
    r = r ? wait_for(s, 1) : 1;
    LONG bad = 0; socklen_t n = sizeof bad;
    so->getsockopt(s, SOL_SOCKET, SO_ERROR, &bad, &n);
    did("connected", r);
    if (r != 1 || bad) { printf("  error %ld\n", (long)bad); so->CloseSocket(s); return -1; }
    return s;
}

static SSL *tls;
static int transfer(int s, char *b, int n, int writing)
{
    for (;;) {
        int r, w = writing;
        if (tls) {
            r = writing ? am->SSL_write(tls, b, n) : am->SSL_read(tls, b, n);
            if (r > 0) return r;
            int e = am->SSL_get_error(tls, r);
            if (e == SSL_ERROR_ZERO_RETURN) return 0;
            if (e != SSL_ERROR_WANT_READ && e != SSL_ERROR_WANT_WRITE) return e == SSL_ERROR_SYSCALL && r == 0 ? 0 : -1;
            w = e == SSL_ERROR_WANT_WRITE;
        } else {
            r = writing ? so->send(s, b, n, 0) : so->recv(s, b, n, 0);
            if (r >= 0) return r;
            if (so->Errno() != EWOULDBLOCK) return -1;
        }
        r = wait_for(s, w);
        if (r <= 0) { printf("  %s while waiting\n", r ? "Ctrl-C" : "too late"); return -1; }
    }
}

static int get(const char *address, const char *file, int insecure, int badhost, char *next)
{
    char host[200], head[8192], line[1200];
    int port, secure = !strncmp(address, "https://", 8), have = 0, status = 0;
    const char *p = strstr(address, "://") + 3, *path = strchr(p, '/');
    snprintf(host, sizeof host, "%.*s", (int)(path - p), p);
    port = secure ? 443 : 80;
    char *colon = strchr(host, ':');
    if (colon) { port = atoi(colon + 1); *colon = 0; }
    printf("-- %s\n", address);
    *next = 0;
    int s = dial(host, port);
    if (s < 0) return -1;
    SSL_CTX *c = NULL;
    if (secure) {
        c = am->TLS_client_method() ? am->SSL_CTX_new(am->TLS_client_method()) : NULL; did("context", c != NULL);
        did("CA files", am->SSL_CTX_set_default_verify_paths(c));
        am->SSL_CTX_set_verify(c, insecure ? SSL_VERIFY_NONE : SSL_VERIFY_PEER, NULL);
        tls = am->SSL_new(c);
        am->SSL_set_fd(tls, s);
        am->SSL_ctrl(tls, SSL_CTRL_SET_TLSEXT_HOSTNAME, TLSEXT_NAMETYPE_host_name, host);
        am->X509_VERIFY_PARAM_set1_host(am->SSL_get0_param(tls), badhost ? "wrong.example" : host, 0);
        int r;
        while ((r = am->SSL_connect(tls)) != 1) {
            int e = am->SSL_get_error(tls, r);
            if ((e != SSL_ERROR_WANT_READ && e != SSL_ERROR_WANT_WRITE) || wait_for(s, e == SSL_ERROR_WANT_WRITE) != 1) {
                printf("  SSL error %d, certificate: %ld %s\n", e, (long)am->SSL_get_verify_result(tls), am->X509_verify_cert_error_string(am->SSL_get_verify_result(tls)));
                break;
            }
        }
        did("TLS", r);
        if (r != 1) goto out;
        printf("  %s, certificate: %ld %s\n", am->SSL_get_version(tls), (long)am->SSL_get_verify_result(tls), am->X509_verify_cert_error_string(am->SSL_get_verify_result(tls)));
    }
    snprintf(line, sizeof line, "GET %s HTTP/1.0\r\nHost: %s\r\nUser-Agent: Mozilla/5.0 (compatible)\r\nAccept: */*\r\nConnection: close\r\n\r\n", path, host);
    did("asked", transfer(s, line, strlen(line), 1));
    char *body = NULL;
    while (have < (int)sizeof head - 1 && !body) {
        int n = transfer(s, head + have, sizeof head - 1 - have, 0);
        if (n <= 0) break;
        have += n; head[have] = 0;
        body = strstr(head, "\r\n\r\n");
    }
    did("answer", have);
    if (!body) goto out;
    *body = 0; body += 4;
    printf("%s\n", head);
    status = atoi(strchr(head, ' ') + 1);
    for (char *l = head; (l = strstr(l, "\r\n")); ) { l += 2; if (!strncasecmp(l, "Location:", 9)) { l += 9 + strspn(l + 9, " "); snprintf(next, 1000, "%.*s", (int)strcspn(l, "\r\n"), l); } }
    if (status == 200) {
        BPTR f = IDOS->Open(file, MODE_NEWFILE);
        long total = have - (body - head);
        static char b[32768];
        IDOS->Write(f, body, total);
        int n;
        while ((n = transfer(s, b, sizeof b, 0)) > 0) { IDOS->Write(f, b, n); total += n; }
        IDOS->Close(f);
        did("end of the data", n); did("bytes", total);
    }
out:
    if (tls) { am->SSL_free(tls); tls = NULL; }
    if (c) am->SSL_CTX_free(c);
    so->CloseSocket(s);
    return status;
}

static int unpack(int c, char **v)
{
    struct Library *l;
    struct XadMasterIFace *x = (struct XadMasterIFace *)open_it(&l, "xadmaster.library", 12);
    if (!x) return 20;
    struct xadArchiveInfo *ai = x->xadAllocObjectA(XADOBJ_ARCHIVEINFO, NULL);
    xadERROR e = x->xadGetInfo(ai, XAD_INFILENAME, v[2], TAG_DONE);
    printf("info: %ld %s\n", (long)e, x->xadGetErrorText(e));
    for (struct xadFileInfo *f = e ? NULL : ai->xai_FileInfo; f; f = f->xfi_Next) {
        if (c == 3) printf("%10ld %s\n", (long)f->xfi_Size, f->xfi_FileName);
        else if (!strcmp(f->xfi_FileName, v[3])) {
            e = x->xadFileUnArc(ai, XAD_OUTFILENAME, v[4], XAD_ENTRYNUMBER, f->xfi_EntryNumber, XAD_OVERWRITE, TRUE, TAG_DONE);
            printf("unpacked: %ld %s\n", (long)e, x->xadGetErrorText(e));
        }
    }
    x->xadFreeInfo(ai);
    x->xadFreeObjectA(ai, NULL);
    IExec->DropInterface((struct Interface *)x); IExec->CloseLibrary(l);
    return e ? 20 : 0;
}

int main(int c, char **v)
{
    if (c >= 3 && (!strcmp(v[1], "LIST") || !strcmp(v[1], "UNPACK"))) return unpack(c, v);
    if (c < 4) return 20;
    int insecure = 0, badhost = 0, r = -1, e = -1;
    char address[1000], next[1000];
    for (int i = 4; i < c; i++) { insecure |= !strcmp(v[i], "insecure"); badhost |= !strcmp(v[i], "badhost"); if (atoi(v[i])) seconds = atoi(v[i]); }
    began = now();
    so = (struct SocketIFace *)open_it(&sockets, "bsdsocket.library", 4);
    did("sockets", so != NULL);
    if (so && (ma = (struct AmiSSLMasterIFace *)open_it(&master, "amisslmaster.library", 5)))
        e = ma->OpenAmiSSLTags(AMISSL_V3xx, AmiSSL_UsesOpenSSLStructs, FALSE, AmiSSL_GetIAmiSSL, &am, AmiSSL_GetAmiSSLBase, &ssl_base,
                               AmiSSL_ISocket, so, AmiSSL_ErrNoPtr, &errno, TAG_DONE);
    did("AmiSSL (0 is right)", e);
    if (!e && ssl_base) printf("amissl.library %d.%d\n", ssl_base->lib_Version, ssl_base->lib_Revision);
    snprintf(address, sizeof address, "%s", v[2]);
    for (int i = 0; so && i < 5; i++) {
        if (!strncmp(address, "https:", 6) && e) break;
        r = get(address, v[3], insecure, badhost, next);
        if (r < 300 || r > 399 || !*next) break;
        strcpy(address, next);
    }
    if (!e) ma->CloseAmiSSL();
    if (ma) IExec->DropInterface((struct Interface *)ma);
    if (master) IExec->CloseLibrary(master);
    if (so) IExec->DropInterface((struct Interface *)so);
    if (sockets) IExec->CloseLibrary(sockets);
    did("result", r);
    return r == 200 ? 0 : 20;
}
