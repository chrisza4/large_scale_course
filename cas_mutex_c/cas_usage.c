#include <inttypes.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "atomic.h"

#define ITERATIONS 100000

_Alignas(8) static int64_t balance = 0;

static void *increase_balance(void *arg) {
    const int increase_by = *(const int *)arg;

    for (int i = 0; i < ITERATIONS; ++i) {
        int64_t expected;
        do {
            // Intentionally use a plain read: but there is an edge case due to possible compiler optimization
            // So this is not 100% correct, but can demonstrate concept
            expected = balance;
        } while (!compare_and_swap(&balance, expected, expected + increase_by));
    }

    return NULL;
}

int main(void) {
    pthread_t threads[2];
    int increase_by = 3;

    for (int i = 0; i < 2; ++i) {
        if (pthread_create(&threads[i], NULL, increase_balance, &increase_by) != 0) {
            fprintf(stderr, "pthread_create failed\n");
            exit(EXIT_FAILURE);
        }
    }

    for (int i = 0; i < 2; ++i) {
        if (pthread_join(threads[i], NULL) != 0) {
            fprintf(stderr, "pthread_join failed\n");
            exit(EXIT_FAILURE);
        }
    }

    const int64_t expected = 2 * (int64_t)ITERATIONS * increase_by;
    printf("Expected balance: %" PRId64 " | Actual balance: %" PRId64 "\n",
           expected, balance);
    return balance == expected ? EXIT_SUCCESS : EXIT_FAILURE;
}
