#include <stdint.h>
#include <stdbool.h>
#include <stdio.h>


static bool compare_and_swap(int64_t *ptr, int64_t expected, int64_t desired) {
    int64_t old = expected;
#if defined(__aarch64__)
    // Requires ARMv8.1-A or later (LSE).
    __asm__ volatile (
        "casal %[old], %[desired], [%[ptr]]"
        : [old] "+r" (old)
        : [desired] "r" (desired), [ptr] "r" (ptr)
        : "memory"
    );
#elif defined(__x86_64__)
    __asm__ volatile (
        "lock cmpxchgq %[desired], %[value]"
        : "+a" (old), [value] "+m" (*ptr)
        : [desired] "r" (desired)
        : "memory", "cc"
    );
#else
#error "Use GCC/Clang in GNU mode targeting ARM64 (LSE) or x86-64."
#endif
    return old == expected;
}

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
