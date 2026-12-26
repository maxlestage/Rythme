// C has no table in its library: a simple one, with a list per place.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define PLACES 8192

struct word {
    struct word *next;
    int64_t count;
    char text[];
};

static struct word *table[PLACES];

int main(int argc, char **argv) {
    (void)argc;
    int64_t n = atoll(argv[1]), x = 42, len = 0;
    for (int64_t i = 0; i < n; i++) {
        x = (x * 1103515245 + 12345) % 2147483648;
        char text[32];
        snprintf(text, sizeof text, "mot%lld", (long long)(x / 65536 % 5000));
        uint32_t hash = 2166136261u;
        for (const char *c = text; *c; c++) hash = (hash ^ (unsigned char)*c) * 16777619u;
        struct word **place = &table[hash % PLACES], *w = *place;
        while (w && strcmp(w->text, text) != 0) w = w->next;
        if (!w) {
            w = malloc(sizeof *w + strlen(text) + 1);
            strcpy(w->text, text);
            w->count = 0;
            w->next = *place;
            *place = w;
            len++;
        }
        w->count++;
    }
    const char *best = "";
    int64_t most = 0;
    for (int i = 0; i < PLACES; i++) {
        for (struct word *w = table[i]; w; w = w->next) {
            if (w->count > most || (w->count == most && strcmp(w->text, best) < 0)) {
                best = w->text;
                most = w->count;
            }
        }
    }
    printf("%lld %s %lld\n", (long long)len, best, (long long)most);
}
