/* Independent interface declarations, 64-bit Windows only. Public Microsoft
 * Excel C API reference: data-types-used-by-excel, xlfregister-form-1,
 * calling-into-excel-from-the-dll-or-xll (Microsoft Learn; PROVENANCE.md).
 * No SDK header is used. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#if !defined(_WIN64)
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The reference form holds a 4-byte count and a 16-byte rectangle: 20 bytes,
 * rounded to 24 by the union's 8-byte alignment. The 4-byte type at offset 24
 * and tail alignment therefore make the complete 64-bit value 32 bytes. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "64-bit Windows ABI");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
       xltypeMulti = 64, xltypeMissing = 128, xltypeNil = 256, xltypeInt = 2048,
       xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
/* MdCallBack12 uses count/argument-vector/result order, unlike Excel12v. */
typedef int (__cdecl *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
