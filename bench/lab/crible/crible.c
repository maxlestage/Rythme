#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv) {
    (void)argc;
    int64_t n = atoll(argv[1]);
    bool *prime = malloc(n + 1);
    memset(prime, true, n + 1);
    for (int64_t i = 2; i <= n; i++) {
        if (prime[i] && i * i <= n) {
            for (int64_t j = i * i; j <= n; j += i) prime[j] = false;
        }
    }
    int64_t found = 0, greatest = 0;
    for (int64_t i = 2; i <= n; i++) {
        if (prime[i]) {
            found++;
            greatest = i;
        }
    }
    printf("%lld %lld\n", (long long)found, (long long)greatest);
    free(prime);
}
