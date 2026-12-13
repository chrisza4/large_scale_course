#ifndef CAS_MUTEX_ATOMIC_H
#define CAS_MUTEX_ATOMIC_H

#include <stdbool.h>
#include <stdint.h>

// Implemented in atomic.S. Memory must be naturally aligned.
bool compare_and_swap(int64_t *ptr, int64_t expected, int64_t desired);

#endif
