/* The same with libcurl.a and OpenSSL, both linked in: curlget <address> <file> [insecure|cancel]. A test, not part of Alpaca. */
#include <curl/curl.h>
#include <stdio.h>
#include <string.h>
static const char stack[] __attribute__((used)) = "$STACK: 262144";
static int moved(void *p, curl_off_t all, curl_off_t now, curl_off_t a, curl_off_t b)
{
    static int calls; (void)a; (void)b;
    if (p && calls > 20) { printf("  cancelled\n"); return 1; }
    if (calls++ % 50 == 0) printf("  %ld of %ld\n", (long)now, (long)all);
    return 0;
}
int main(int c, char **v)
{
    char why[CURL_ERROR_SIZE] = "";
    long status = 0; double seconds = 0;
    if (c < 3) return 20;
    printf("%s\n", curl_version());
    curl_global_init(CURL_GLOBAL_DEFAULT);
    CURL *h = curl_easy_init();
    FILE *f = fopen(v[2], "wb");
    curl_easy_setopt(h, CURLOPT_URL, v[1]);
    curl_easy_setopt(h, CURLOPT_FOLLOWLOCATION, 1L);
    curl_easy_setopt(h, CURLOPT_MAXREDIRS, 5L);
    curl_easy_setopt(h, CURLOPT_PROTOCOLS_STR, "http,https");
    curl_easy_setopt(h, CURLOPT_FAILONERROR, 1L);
    curl_easy_setopt(h, CURLOPT_NOSIGNAL, 1L);
    curl_easy_setopt(h, CURLOPT_CONNECTTIMEOUT, 15L);
    curl_easy_setopt(h, CURLOPT_LOW_SPEED_LIMIT, 1L); curl_easy_setopt(h, CURLOPT_LOW_SPEED_TIME, 15L);
    curl_easy_setopt(h, CURLOPT_USERAGENT, "Mozilla/5.0 (compatible)");
    curl_easy_setopt(h, CURLOPT_ERRORBUFFER, why);
    curl_easy_setopt(h, CURLOPT_WRITEDATA, f);
    curl_easy_setopt(h, CURLOPT_XFERINFOFUNCTION, moved); curl_easy_setopt(h, CURLOPT_NOPROGRESS, 0L);
    int cancel = c > 3 && !strcmp(v[3], "cancel"); if (cancel) c = 3, curl_easy_setopt(h, CURLOPT_XFERINFODATA, v[3]);
    curl_easy_setopt(h, CURLOPT_REDIR_PROTOCOLS_STR, "http,https");
    if (c > 3) { curl_easy_setopt(h, CURLOPT_SSL_VERIFYPEER, 0L); curl_easy_setopt(h, CURLOPT_SSL_VERIFYHOST, 0L); }
    else curl_easy_setopt(h, CURLOPT_CAPATH, "AmiSSL:Certs");
    CURLcode r = curl_easy_perform(h);
    curl_easy_getinfo(h, CURLINFO_RESPONSE_CODE, &status); curl_easy_getinfo(h, CURLINFO_TOTAL_TIME, &seconds);
    fclose(f);
    char *last = NULL; curl_easy_getinfo(h, CURLINFO_EFFECTIVE_URL, &last); printf("from %s\n", last ? last : "?");
    printf("result %d (%s) %s, status %ld, %.1f s\n", r, curl_easy_strerror(r), why, status, seconds);
    curl_easy_cleanup(h); curl_global_cleanup();
    return r ? 20 : 0;
}
