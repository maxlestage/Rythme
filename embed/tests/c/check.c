/* The functions of rythme.h, from C. */
#include <stdio.h>
#include <string.h>
#include "rythme.h"

static int done, bad;

static void same(char *got, const char *wanted) {
    if (strcmp(got, wanted) == 0) done++;
    else { bad++; printf("got %s\nnot %s\n", got, wanted); }
    rythme_free(got);
}

static void has(char *got, const char *part) {
    if (strstr(got, part)) done++;
    else { bad++; printf("%s\nhas no %s\n", got, part); }
    rythme_free(got);
}

int main(void) {
    char *answer;
    RythmeProgram *p = rythme_open("print(\"on\")\nfn hello(name) = \"Hello {name}!\"\nfn bad(xs) = xs[9]\n", NULL, &answer);
    same(answer, "{\"output\":\"on\\n\",\"warnings\":[]}");
    same(rythme_call(p, "hello", "[\"Ada\"]"), "{\"value\":\"Hello Ada!\",\"output\":\"\"}");
    has(rythme_call(p, "bad", "[[1]]"), "\"code\":\"E007\"");
    has(rythme_call(p, "hello", NULL), "\"code\":\"E004\"");
    has(rythme_call(NULL, "hello", NULL), "no program");
    rythme_close(p);
    rythme_close(NULL);
    rythme_free(NULL);
    p = rythme_open("1 +", "{\"language\": \"fr\"}", &answer);
    if (p) bad++;
    has(answer, "erreur[E001]");
    if (rythme_open("1", "{", NULL)) bad++;
    p = rythme_open("fn f() = 1", NULL, NULL);
    same(rythme_call(p, "f", NULL), "{\"value\":1,\"output\":\"\"}");
    rythme_close(p);
    printf("c: %d ok, %d wrong (Rythme %s)\n", done, bad, rythme_version());
    return bad != 0;
}
