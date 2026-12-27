/* Alpaca's downloader: a program of its own, because libcurl and OpenSSL are ten times as large as the rest of the runtime.
   The builder adds it only to packages that name a file to download, and the runtime starts it: src/download.c.
     alpaca-fetch <address> <file> <largest size> <place of a Fetching, in hexadecimal>
   It doesn't look at the server's certificate: the package has the checksum of the file, and nothing else is accepted.
   A check would only fail where the clock is wrong or the system's certificates are old, as on many an Amiga. */
#include "../src/fetching.h"
#include <curl/curl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char version[] __attribute__((used)) = "$VER: alpaca-fetch " VERSION " (" DATE ")";
static const char stack[] __attribute__((used)) = "$STACK: 262144";
static curl_off_t largest;
static int too_large;

static int moved(void *p, curl_off_t all, curl_off_t now, curl_off_t a, curl_off_t b)
{
    Fetching *f = p;
    (void)a; (void)b; (void)all;
    f->beat++;
    f->now = (uint32_t)now;
    if (now > largest) too_large = 1;                            /* a server that doesn't say how much there is */
    return f->cancel || too_large;
}

int main(int c, char **v)
{
    if (c != 5) return 20;
    Fetching *f = (Fetching *)strtoul(v[4], NULL, 16);
    if (!f || f->magic != FETCHING) return 20;
    f->beat++;
    largest = strtoul(v[3], NULL, 10);
    long status = 0;
    CURLcode r = curl_global_init(CURL_GLOBAL_DEFAULT);
    CURL *h = r ? NULL : curl_easy_init();
    FILE *to = h ? fopen(v[2], "wb") : NULL;
    if (to) {
        curl_easy_setopt(h, CURLOPT_URL, v[1]);
        curl_easy_setopt(h, CURLOPT_PROTOCOLS_STR, "http,https");
        curl_easy_setopt(h, CURLOPT_REDIR_PROTOCOLS_STR, "http,https");
        curl_easy_setopt(h, CURLOPT_FOLLOWLOCATION, 1L);
        curl_easy_setopt(h, CURLOPT_MAXREDIRS, 5L);
        curl_easy_setopt(h, CURLOPT_FAILONERROR, 1L);
        curl_easy_setopt(h, CURLOPT_NOSIGNAL, 1L);
        curl_easy_setopt(h, CURLOPT_CONNECTTIMEOUT, 20L);
        curl_easy_setopt(h, CURLOPT_LOW_SPEED_LIMIT, 1L);
        curl_easy_setopt(h, CURLOPT_LOW_SPEED_TIME, 30L);
        curl_easy_setopt(h, CURLOPT_SSL_VERIFYPEER, 0L);
        curl_easy_setopt(h, CURLOPT_SSL_VERIFYHOST, 0L);
        curl_easy_setopt(h, CURLOPT_USERAGENT, "curl/" LIBCURL_VERSION);
        curl_easy_setopt(h, CURLOPT_WRITEDATA, to);
        curl_easy_setopt(h, CURLOPT_XFERINFOFUNCTION, moved);
        curl_easy_setopt(h, CURLOPT_XFERINFODATA, f);
        curl_easy_setopt(h, CURLOPT_NOPROGRESS, 0L);
        r = curl_easy_perform(h);
        curl_easy_getinfo(h, CURLINFO_RESPONSE_CODE, &status);
        if (fclose(to) && !r) r = CURLE_WRITE_ERROR;
    } else if (!r) r = CURLE_WRITE_ERROR;
    snprintf(f->text, sizeof f->text, "%s", curl_easy_strerror(r));
    if (h) curl_easy_cleanup(h);
    curl_global_cleanup();
    if (f->cancel) f->result = FETCH_CANCELLED;
    else if (!r) f->result = FETCH_OK;
    else if (too_large) f->result = FETCH_OTHER_FILE;
    else if (r == CURLE_WRITE_ERROR) f->result = FETCH_DISK;
    else if (status >= 400) f->result = status >= 500 ? FETCH_FAILED : FETCH_GONE;
    else if (r == CURLE_COULDNT_RESOLVE_PROXY || r == CURLE_COULDNT_RESOLVE_HOST || r == CURLE_COULDNT_CONNECT || (r == CURLE_OPERATION_TIMEDOUT && !status)) f->result = FETCH_NO_SERVER;
    else if (r == CURLE_PARTIAL_FILE || r == CURLE_OPERATION_TIMEDOUT || r == CURLE_RECV_ERROR || r == CURLE_SEND_ERROR || r == CURLE_GOT_NOTHING) f->result = FETCH_BROKEN;
    else f->result = FETCH_FAILED;
    f->done = 1;                                                 /* it can be freed from now on */
    return r ? 20 : 0;
}
