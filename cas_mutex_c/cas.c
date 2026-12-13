#include <stdint.h>
#include <stdbool.h>
#include <stdio.h>

#include "atomic.h"

int main(void) {
    printf("=== CAS Demo ===\n");
    _Alignas(8) int64_t value = 42;
    printf("Initial state: value = %lld\n", (long long)value);
    bool ok = compare_and_swap(&value, 42, 100);
    printf("CAS(42 → 100): %s | value = %lld\n",
           ok ? "✓ swapped" : "✗ failed", (long long)value);

    ok = compare_and_swap(&value, 42, 999);
    printf("CAS(42 → 999): %s | value = %lld\n",
           ok ? "✓ swapped" : "✗ failed", (long long)value);
    return 0;
}
