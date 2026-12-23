/* Own declarations of the Excel C API that the XLL uses.
 *
 * Source: the public C API reference (interface facts only). No SDK header is used or copied.
 * 64-bit Windows only: the layout and the checks below are for the 64-bit XLOPER12.
 */
#ifndef XLL_ABI_H
#define XLL_ABI_H

#include <stddef.h>
#include <stdint.h>

#if !defined(_WIN64)
#error "xll_abi.h is for 64-bit Windows only"
#endif

/* One UTF-16 code unit. A counted string has its length in item 0. */
typedef uint16_t XCHAR;

typedef struct xloper12 XLOPER12;

/* A block of cells, row by row. */
struct xll_array {
    XLOPER12 *lparray;
    int32_t rows;
    int32_t columns;
};

/* The value part is the largest member (a pointer and two 32-bit integers, or a pointer and a
 * 32-bit integer plus padding): 16 bytes, 8-byte aligned. The type code (32 bits) follows at
 * offset 16. The size is 20 rounded up to the alignment of 8: 24 bytes. */
struct xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct xll_array array;
        unsigned char padding[16];
    } val;
    uint32_t xltype;
};

_Static_assert(sizeof(XCHAR) == 2, "XCHAR is 16 bits");
_Static_assert(sizeof(XLOPER12) == 24, "XLOPER12 is 24 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 16, "xltype follows the 16-byte value");

/* Type codes. */
enum {
    xltypeNum = 0x0001,
    xltypeStr = 0x0002,
    xltypeBool = 0x0004,
    xltypeRef = 0x0008,
    xltypeErr = 0x0010,
    xltypeFlow = 0x0020,
    xltypeMulti = 0x0040,
    xltypeMissing = 0x0080,
    xltypeNil = 0x0100,
    xltypeSRef = 0x0400,
    xltypeInt = 0x0800,
    xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000,
    xltypeMask = 0x0FFF
};

/* Error codes. */
enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

/* Return codes of Excel12v. */
enum { xlretSuccess = 0, xlretAbort = 1, xlretInvXlfn = 2, xlretInvCount = 4, xlretInvXloper = 8, xlretStackOvfl = 16, xlretFailed = 32 };

/* Function numbers. The special numbers have this bit set. */
enum {
    xlSpecial = 0x4000,
    xlfRegister = 149,
    xlFree = 0 | xlSpecial,
    xlCoerce = 2 | xlSpecial,
    xlGetName = 9 | xlSpecial
};

/* The call back that the host exports: function number, count, operands, result. */
typedef int (*xll_callback12)(int xlfn, int count, XLOPER12 **opers, XLOPER12 *res);

#endif
