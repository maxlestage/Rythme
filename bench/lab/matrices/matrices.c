#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static double *made(int64_t n, int64_t a, int64_t b) {
    double *m = malloc(n * n * sizeof(double));
    for (int64_t k = 0; k < n * n; k++) m[k] = (double)((k * a + b) % 10);
    return m;
}

int main(int argc, char **argv) {
    (void)argc;
    int64_t n = atoll(argv[1]);
    double *a = made(n, 7, 1), *b = made(n, 3, 2), *c = malloc(n * n * sizeof(double));
    for (int64_t i = 0; i < n; i++) {
        for (int64_t j = 0; j < n; j++) {
            double s = 0;
            for (int64_t k = 0; k < n; k++) s += a[i * n + k] * b[k * n + j];
            c[i * n + j] = s;
        }
    }
    double sum = 0;
    for (int64_t k = 0; k < n * n; k++) sum += c[k];
    printf("%lld %lld %lld\n", (long long)c[0], (long long)c[n * n - 1], (long long)sum);
    free(a);
    free(b);
    free(c);
}
