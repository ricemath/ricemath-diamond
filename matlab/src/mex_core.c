/* MEX gateway of ricemath.diamond: mex('version'), mex('functions'), mex(name, arg1, ...). */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_diamond.h"
#define RM_MEX_MAX_ARGS 4U
#define RM_MEX_ID "ricemath:diamond:"
#define fail_invalid(text) mexErrMsgIdAndTxt(RM_MEX_ID "invalid_input", "%s", (text))

static double element(const mxArray *arg, size_t index)
{
    const size_t at = mxGetNumberOfElements(arg) == 1U ? 0U : index;
    if (mxGetClassID(arg) == mxSINGLE_CLASS) {
        return (double)((const float *)mxGetData(arg))[at];
    }
    return ((const double *)mxGetData(arg))[at];
}

static void check_error(int32_t code, const rm_diamond_error_detail *det)
{
    if (code != 0) {
        char id[96];
        (void)snprintf(id, sizeof id, RM_MEX_ID "%s", rm_diamond_error_kind_name(code));
        mexErrMsgIdAndTxt(id, "%.100s: %.100s", det->field, det->reason);
    }
}

static mxArray *column_result(const double *values, size_t count, int single)
{
    mxArray *result = mxCreateNumericMatrix((mwSize)count, 1,
                                            single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t k = 0; k < count; k++) {
        if (single != 0) {
            ((float *)mxGetData(result))[k] = (float)values[k];
        } else {
            ((double *)mxGetData(result))[k] = values[k];
        }
    }
    return result;
}

#include "ricemath_diamond_mex_table.h"

static mxArray *run_slice(const rm_mex_entry *entry, const mxArray *const *args)
{
    int single = 0;
    for (size_t k = 0; k < entry->nargs; k++) {
        const mxArray *arg = args[k];
        const mxClassID cls = mxGetClassID(arg);
        const size_t count = mxGetNumberOfElements(arg);
        const char kind = entry->kinds[k];
        if ((cls != mxDOUBLE_CLASS && cls != mxSINGLE_CLASS) || mxIsComplex(arg) != 0 ||
            mxIsSparse(arg) != 0 || mxGetNumberOfDimensions(arg) != 2U) {
            fail_invalid("arguments must be full real double or single vectors or scalars");
        }
        single |= cls == mxSINGLE_CLASS ? 1 : 0;
        if (kind == 'c' || kind == 'v') {
            if ((count != 0U && mxGetM(arg) != 1U && mxGetN(arg) != 1U) ||
                (kind == 'c' && (count % 2U != 0U || count > 2U * RM_DIAMOND_MAX_ENTRIES))) {
                fail_invalid("slice arguments must be vectors with complete complex entries");
            }
        } else if (count != 1U) {
            fail_invalid("scalar arguments must contain one value");
        } else if (kind == 'n') {
            const double value = element(arg, 0U);
            if (!isfinite(value) || value < 0.0 || value > 4294967295.0 || value != floor(value)) {
                fail_invalid("an integer argument is not a non-negative integer");
            }
        }
    }
    return entry->slice(args, single);
}

/* Check classes and shapes; return the argument whose shape the result takes. */
static const mxArray *pick_shape(size_t nargs, const mxArray *const *args, int *single)
{
    const mxArray *shape = args[0];
    for (size_t i = 0; i < nargs; i++) {
        const mxClassID cls = mxGetClassID(args[i]);
        if (mxIsNumeric(args[i]) == 0 || mxIsComplex(args[i]) != 0 || mxIsSparse(args[i]) != 0 ||
            (cls != mxDOUBLE_CLASS && cls != mxSINGLE_CLASS)) {
            fail_invalid("arguments must be real arrays of class double or single");
        }
        *single |= cls == mxSINGLE_CLASS ? 1 : 0;
        if (mxGetNumberOfElements(shape) == 1U) {
            shape = args[i];
        }
    }
    for (size_t i = 0; i < nargs; i++) {
        const mwSize nd = mxGetNumberOfDimensions(shape);
        if (mxGetNumberOfElements(args[i]) != 1U &&
            (mxGetNumberOfDimensions(args[i]) != nd ||
             memcmp(mxGetDimensions(args[i]), mxGetDimensions(shape),
                    (size_t)nd * sizeof(mwSize)) != 0)) {
            fail_invalid("array arguments must have the same size, or be scalars");
        }
    }
    return shape;
}

static mxArray *run(const rm_mex_entry *entry, const mxArray *const *args)
{
    if (entry->slice != NULL) {
        return run_slice(entry, args);
    }
    int single = 0;
    const mxArray *shape = pick_shape(entry->nargs, args, &single);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                           single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t i = 0; i < mxGetNumberOfElements(shape); i++) {
        double a[RM_MEX_MAX_ARGS] = {0.0};
        double value = 0.0;
        rm_diamond_error_detail det;
        (void)memset(&det, 0, sizeof det);
        for (size_t j = 0; j < entry->nargs; j++) {
            a[j] = element(args[j], i);
            if (entry->kinds[j] == 'n' && (a[j] < 0.0 || a[j] > 4294967295.0 || a[j] != floor(a[j]))) {
                fail_invalid("an integer argument is not a non-negative integer");
            }
        }
        const int32_t code = entry->call(a, single, &value, &det);
        if (code != 0) {
            char id[96];
            (void)snprintf(id, sizeof id, RM_MEX_ID "%s", rm_diamond_error_kind_name(code));
            mexErrMsgIdAndTxt(id, "%.100s: %.100s", det.field, det.reason);
        }
        if (single != 0) {
            ((float *)mxGetData(result))[i] = (float)value;
        } else {
            ((double *)mxGetData(result))[i] = value;
        }
    }
    return result;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    (void)nlhs;
    const char *name = (nrhs >= 1 && mxIsChar(prhs[0]) != 0) ? mxArrayToString(prhs[0]) : NULL;
    if (name == NULL) {
        fail_invalid("the first argument must be a command or function name");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_diamond_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix((mwSize)RM_MEX_COUNT, 1);
        for (size_t i = 0; i < RM_MEX_COUNT; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_mex_table[i].name));
        }
        return;
    }
    for (size_t i = 0; i < RM_MEX_COUNT; i++) {
        if (strcmp(rm_mex_table[i].name, name) != 0) {
            continue;
        }
        if ((size_t)(nrhs - 1) != rm_mex_table[i].nargs || nrhs < 2) {
            fail_invalid("wrong number of arguments for this function");
            return;
        }
        plhs[0] = run(&rm_mex_table[i], &prhs[1]);
        return;
    }
    fail_invalid("unknown function name");
}
