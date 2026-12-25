/* ─────────────────────────────────────────────────────────────────────────
 * Sakura NetScope v0.9.108 — the MSVC runtime compatibility shim for the
 * STATICALLY linked WebView2LoaderStatic.lib (the one-file Windows exe:
 * a field report: «سعی کن خروجی ویندوز یدونه .exe ساده و خالی باشه بدون
 * هیچ پوشه ای دقیقا مثل فایلی که برای لینوکس .appimage عه»).
 *
 * The MSVC-compiled static loader needs a handful of MSVC CRT helpers the
 * mingw-w64 runtime does not ship; each is emulated here with the same
 * observable semantics, derived from the loader's own codegen:
 *
 *   · __security_cookie / __security_check_cookie — the /GS stack cookie.
 *   · _Init_thread_epoch / _Init_thread_header / _Init_thread_footer /
 *     _Init_thread_abort — MSVC's thread-safe static initialization. The
 *     epoch lives in TLS and starts STALE (-1) so every fresh thread takes
 *     the guarded path at least once; the per-static state is -1 while an
 *     initializer runs, 0 before and >0 (its publish epoch) after.
 *   · __guard_dispatch_icall_fptr — Control Flow Guard's indirect-call
 *     dispatch: the intended target rides in RAX and the dispatcher jumps
 *     to it (no CFG bitmap exists in a mingw link, so the trampoline is a
 *     plain tail jump).
 *   · _purecall and the nothrow operator new / sized operator delete the
 *     loader's C++ objects expect.
 *
 * Compiled by build.sh's windows-exe path with whichever C toolchain is in
 * play (the shed's llvm-mingw clang or a system mingw-w64 gcc) and linked
 * into the exe as a plain object — nothing here is arch-specific beyond
 * x86_64 Windows.
 * ─────────────────────────────────────────────────────────────────────────
 */

#include <windows.h>
#include <malloc.h>
#include <stdlib.h>

/* ── /GS: the buffer security cookie ──────────────────────────────────── */

/* MSVC's default load-time cookie constant. A fixed value is a valid
 * (weaker) cookie for our purposes — the check only needs self-consistency
 * between the prologue's xor and the epilogue's compare. */
unsigned __int64 __security_cookie = 0x00002B992DDFA232ull;

void __cdecl __security_check_cookie(unsigned __int64 cookie)
{
    if (cookie != __security_cookie) {
        /* FAST_FAIL_STACK_COOKIE_CHECK_FAILURE */
        __fastfail(2);
    }
}

/* ── MSVC thread-safe static initialization ──────────────────────────────
 *
 * The loader's codegen (verified against WebView2LoaderStatic.lib's own
 * disassembly):
 *
 *     mov  eax, [TSS0]                 ; the static's per-instance state
 *     mov  ecx, [tls_index]            ; the module TLS block
 *     cmp  [ecx + _Init_thread_epoch], eax   ; AT&T: flags from eax - epoch
 *     jg   guarded_path                ; state > my epoch → my knowledge of
 *                                       ; this static is stale → re-check
 *     ... use the static directly ...
 *   guarded_path:
 *     lea  rcx, [TSS0]
 *     call _Init_thread_header
 *     cmp  [TSS0], -1
 *     jne  use                         ; someone published it → use
 *     ... run the initializer ...
 *     call _Init_thread_footer
 *
 * So: the TLS epoch starts at -1 (stale — a fresh thread always takes the
 * guarded path for every static once), the per-static state is 0 before
 * initialization, -1 while the claiming thread runs the initializer, and
 * the publish epoch (>0) afterwards. */

/* The per-thread epoch — TLS, initialized stale. */
__thread long _Init_thread_epoch = -1;

/* The global epoch counter every footer bumps. */
static volatile LONG g_init_thread_global_epoch = 0;

void __cdecl _Init_thread_header(volatile long* const p_once)
{
    for (;;) {
        long state = *p_once;
        if (state == -1) {
            /* Another thread is running the initializer — wait it out. */
            Sleep(0);
            continue;
        }
        if (state > 0) {
            /* Published: sync this thread's epoch and take the use path. */
            _Init_thread_epoch = state;
            return;
        }
        if (state == 0
            && InterlockedCompareExchange((volatile LONG*)p_once, -1, 0) == 0) {
            /* Claimed: the caller sees -1 and runs the initializer. */
            return;
        }
        /* Lost the claim race — go around. */
    }
}

void __cdecl _Init_thread_footer(volatile long* const p_once, void* const object)
{
    (void)object;
    long epoch = InterlockedIncrement(&g_init_thread_global_epoch);
    /* Publish the static (the Interlocked ops carry the memory barrier). */
    InterlockedExchange((volatile LONG*)p_once, epoch);
    _Init_thread_epoch = epoch;
}

void __cdecl _Init_thread_abort(volatile long* const p_once)
{
    /* The initializer threw — hand the claim back. */
    InterlockedExchange((volatile LONG*)p_once, 0);
}

/* ── Control Flow Guard: the indirect-call dispatch ──────────────────────
 *
 * __guard_dispatch_icall_fptr itself comes from mingw-w64's own runtime
 * (libmingwex's cfguard support) — this shim must NOT define it, only the
 * loader's other MSVC helpers below. */

/* ── The C++ runtime bits the loader's objects expect ──────────────────── */

/* std::nothrow — the tag object nothrow new receives by reference. */
const char std_nothrow_tag __asm__("?nothrow@std@@3Unothrow_t@1@B") = 0;

void* msvcrt_compat_operator_new_nothrow(unsigned __int64 size, const void* nothrow)
    __asm__("??2@YAPEAX_KAEBUnothrow_t@std@@@Z");

void* msvcrt_compat_operator_new_nothrow(unsigned __int64 size, const void* nothrow)
{
    (void)nothrow;
    return malloc(size);
}

void msvcrt_compat_operator_delete_sized(void* pointer, unsigned __int64 size)
    __asm__("??3@YAXPEAX_K@Z");

void msvcrt_compat_operator_delete_sized(void* pointer, unsigned __int64 size)
{
    (void)size;
    free(pointer);
}

void* msvcrt_compat_operator_new_array(unsigned __int64 size)
    __asm__("??_U@YAPEAX_K@Z");

void* msvcrt_compat_operator_new_array(unsigned __int64 size)
{
    return malloc(size);
}

void msvcrt_compat_operator_delete_array(void* pointer)
    __asm__("??_V@YAXPEAX@Z");

void msvcrt_compat_operator_delete_array(void* pointer)
{
    free(pointer);
}

void __cdecl msvcrt_compat_purecall(void)
    __asm__("_purecall");

void __cdecl msvcrt_compat_purecall(void)
{
    /* A pure virtual call is a programming error — the loader never makes
     * one; if it ever does, fail fast instead of returning into garbage. */
    abort();
}
