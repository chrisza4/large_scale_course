#include <stdint.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#ifdef _WIN32
#include <windows.h>
#else
#include <pthread.h>
#endif

// CAS is the atomic primitive used by this spin mutex.
static bool compare_and_swap(volatile int64_t *ptr, int64_t expected, int64_t desired) {
    int64_t old = expected;
#if defined(__aarch64__)
    // Requires ARMv8.1-A or later (LSE).
    __asm__ volatile (
        "casal %[old], %[desired], [%[ptr]]"
        : [old]     "+r" (old)
        : [desired] "r"  (desired),
          [ptr]     "r"  (ptr)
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

static void cas_mutex_lock(volatile int64_t *m) {
    while (!compare_and_swap(m, 0, 1))
        ;
}

static void cas_mutex_unlock(volatile int64_t *m) {
    // Release publishes counter updates before another thread takes the lock.
#if defined(__aarch64__)
    __asm__ volatile ("stlr %x[zero], [%[ptr]]"
                      : : [zero] "r" ((int64_t)0), [ptr] "r" (m) : "memory");
#elif defined(__x86_64__)
    __asm__ volatile ("movq $0, %0" : "=m" (*m) : : "memory");
#endif
}

#define ITERATIONS 100000

_Alignas(8) static volatile int64_t g_mutex = 0;
static volatile int64_t g_counter = 0;

#ifdef _WIN32
static DWORD WINAPI worker(LPVOID arg) {
#else
static void *worker(void *arg) {
#endif
    int use_mutex = (int)(intptr_t)arg;
    for (int i = 0; i < ITERATIONS; i++) {
        if (use_mutex) cas_mutex_lock(&g_mutex);
        // Intentionally racy when use_mutex is false (undefined behavior in C).
        g_counter++;
        if (use_mutex) cas_mutex_unlock(&g_mutex);
    }
#ifdef _WIN32
    return 0;
#else
    return NULL;
#endif
}

static void run_threads(int use_mutex) {
    g_counter = 0;
    g_mutex   = 0;
#ifdef _WIN32
    HANDLE threads[2];
    for (int i = 0; i < 2; ++i) {
        threads[i] = CreateThread(NULL, 0, worker,
                                  (void *)(intptr_t)use_mutex, 0, NULL);
        if (!threads[i]) {
            fprintf(stderr, "CreateThread failed: %lu\n", GetLastError());
            exit(EXIT_FAILURE);
        }
    }
    if (WaitForMultipleObjects(2, threads, TRUE, INFINITE) == WAIT_FAILED) {
        fprintf(stderr, "Thread wait failed: %lu\n", GetLastError());
        exit(EXIT_FAILURE);
    }
    CloseHandle(threads[0]);
    CloseHandle(threads[1]);
#else
    pthread_t t1, t2;
    if (pthread_create(&t1, NULL, worker, (void *)(intptr_t)use_mutex) != 0 ||
        pthread_create(&t2, NULL, worker, (void *)(intptr_t)use_mutex) != 0) {
        fprintf(stderr, "pthread_create failed\n");
        exit(EXIT_FAILURE);
    }
    if (pthread_join(t1, NULL) != 0 || pthread_join(t2, NULL) != 0) {
        fprintf(stderr, "pthread_join failed\n");
        exit(EXIT_FAILURE);
    }
#endif
}

int main(void) {
    printf("=== Mutex Demo ===\n");
    printf("Two threads × %d increments each\n\n", ITERATIONS);

    run_threads(0);
    printf("Without mutex — Expected: %d | Got: %lld | %s\n",
           2 * ITERATIONS, (long long)g_counter,
           g_counter == 2 * ITERATIONS ? "✓ correct" : "✗ race detected");

    run_threads(1);
    printf("With mutex    — Expected: %d | Got: %lld | %s\n",
           2 * ITERATIONS, (long long)g_counter,
           g_counter == 2 * ITERATIONS ? "✓ correct" : "✗ race detected");
    return 0;
}
