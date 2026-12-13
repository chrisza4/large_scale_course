// Preprocessed assembly: no compiler operand constraints.
#ifdef __APPLE__
#define SYMBOL(name) _##name
#else
#define SYMBOL(name) name
#endif

.text
.p2align 2
.globl SYMBOL(compare_and_swap)
SYMBOL(compare_and_swap):
#if defined(__aarch64__)
    // x0 = ptr, x1 = expected, x2 = desired (AAPCS64).
    // Requires ARMv8.1-A LSE, as did the inline implementation.
    .arch armv8.1-a+lse
    mov x3, x1
    casal x3, x2, [x0] // Compare and Swap with Acquire and Release
    cmp x3, x1
    cset w0, eq
    ret
#elif defined(__x86_64__)
#ifdef _WIN32
    // rcx = ptr, rdx = expected, r8 = desired (Windows x64).
    movq %rdx, %rax
    lock cmpxchgq %r8, (%rcx)
#else
    // rdi = ptr, rsi = expected, rdx = desired (System V).
    movq %rsi, %rax
    lock cmpxchgq %rdx, (%rdi) // Compare and exchange
#endif
    sete %al
    movzbl %al, %eax
    ret
#else
#error "Use GCC/Clang targeting ARM64 (LSE) or x86-64."
#endif

#ifdef __ELF__
.section .note.GNU-stack,"",@progbits
#endif
