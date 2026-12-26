/* What <ctype.h> of the C library looks things up in: only plain ASCII. The library's own table is BSD code, whose terms
 * would have to be shown too. With this one it isn't linked. */
enum { UPPER = 1, LOWER = 2, DIGIT = 4, SPACE = 8, PUNCT = 16, CONTROL = 32, HEX = 64, BLANK = 128 };
static const char kinds[128 + 256] = {                           /* room in front for EOF and negative chars, as in the library */
#define C(a, b) [(a) + 128 ... (b) + 128]
    C(0, 8) = CONTROL, C(9, 13) = CONTROL | SPACE, C(14, 31) = CONTROL, C(' ', ' ') = (char)(SPACE | BLANK),
    C('!', '/') = PUNCT, C('0', '9') = DIGIT, C(':', '@') = PUNCT,
    C('A', 'F') = UPPER | HEX, C('G', 'Z') = UPPER, C('[', '`') = PUNCT,
    C('a', 'f') = LOWER | HEX, C('g', 'z') = LOWER, C('{', '~') = PUNCT, C(127, 127) = CONTROL
};
const char *__ctype_ptr = kinds + 128;
