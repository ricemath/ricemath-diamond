/* MEX gateway of ricemath.diamond: one translation unit over the C library.
 * Calls: mex('version'), mex('functions'), mex(name, arg1, ...) with broadcast over the elements. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_diamond.h"
#include "ricemath_diamond_mex_table.h"

#define RM_MEX_MAX_ARGS 4U
#define RM_MEX_ID "ricemath:diamond:"
#define RM_MEX_UINT_LIMIT 4294967295.0

typedef struct rm_mex_plan {
    const mxArray *shape; /* the argument whose dimensions the result takes */
    size_t count;
    int single;
} rm_mex_plan;

static const rm_mex_entry *find_entry(const char *name)
{
    for (size_t i = 0; i < RM_MEX_COUNT; i++) {
        if (strcmp(rm_mex_table[i].name, name) == 0) {
            return &rm_mex_table[i];
        }
    }
    return NULL;
}

static void fail_invalid(const char *text)
{
    mexErrMsgIdAndTxt(RM_MEX_ID "invalid_input", "%s", text);
}

static void fail_status(int32_t code, const rm_diamond_error_detail *det)
{
    char id[96];
    char text[256];
    (void)snprintf(id, sizeof id, RM_MEX_ID "%s", rm_diamond_error_kind_name(code));
    (void)snprintf(text, sizeof text, "%s: %s", det->field, det->reason);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static mxArray *function_names(void)
{
    mxArray *cells = mxCreateCellMatrix((mwSize)RM_MEX_COUNT, 1);
    for (size_t i = 0; i < RM_MEX_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rm_mex_table[i].name));
    }
    return cells;
}

static int same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize ndims = mxGetNumberOfDimensions(a);
    if (ndims != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    const mwSize *da = mxGetDimensions(a);
    const mwSize *db = mxGetDimensions(b);
    for (mwSize i = 0; i < ndims; i++) {
        if (da[i] != db[i]) {
            return 0;
        }
    }
    return 1;
}

/* Check the classes and shapes of the arguments and fill the plan; return 0 on success. */
static int make_plan(size_t nargs, const mxArray *const *args, rm_mex_plan *plan)
{
    plan->shape = args[0];
    plan->single = 0;
    for (size_t i = 0; i < nargs; i++) {
        const mxClassID cls = mxGetClassID(args[i]);
        if (mxIsNumeric(args[i]) == 0 || mxIsComplex(args[i]) != 0) {
            return 1;
        }
        if (cls != mxDOUBLE_CLASS && cls != mxSINGLE_CLASS) {
            return 1;
        }
        if (cls == mxSINGLE_CLASS) {
            plan->single = 1;
        }
        if (mxGetNumberOfElements(plan->shape) == 1U && mxGetNumberOfElements(args[i]) != 1U) {
            plan->shape = args[i];
        }
    }
    plan->count = mxGetNumberOfElements(plan->shape);
    for (size_t i = 0; i < nargs; i++) {
        if (mxGetNumberOfElements(args[i]) != 1U && same_dims(args[i], plan->shape) == 0) {
            return 2;
        }
    }
    return 0;
}

static double element(const mxArray *arg, size_t index)
{
    const size_t at = mxGetNumberOfElements(arg) == 1U ? 0U : index;
    if (mxGetClassID(arg) == mxSINGLE_CLASS) {
        const float *data = (const float *)mxGetData(arg);
        return (double)data[at];
    }
    const double *data = (const double *)mxGetData(arg);
    return data[at];
}

static int is_count(double v)
{
    return v >= 0.0 && v <= RM_MEX_UINT_LIMIT && v == floor(v);
}

static void check_integers(const rm_mex_entry *entry, const double *a)
{
    for (size_t j = 0; j < entry->nargs; j++) {
        if (entry->kinds[j] == 'n' && is_count(a[j]) == 0) {
            fail_invalid("an integer argument is not a non-negative integer");
        }
    }
}

static mxArray *run(const rm_mex_entry *entry, const mxArray *const *args, const rm_mex_plan *plan)
{
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(plan->shape), mxGetDimensions(plan->shape),
                                           plan->single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (size_t i = 0; i < plan->count; i++) {
        double a[RM_MEX_MAX_ARGS] = {0.0};
        double value = 0.0;
        rm_diamond_error_detail det;
        (void)memset(&det, 0, sizeof det);
        for (size_t j = 0; j < entry->nargs; j++) {
            a[j] = element(args[j], i);
        }
        check_integers(entry, a);
        const int32_t code = entry->call(a, plan->single, &value, &det);
        if (code != 0) {
            det.field[sizeof det.field - 1U] = '\0';
            det.reason[sizeof det.reason - 1U] = '\0';
            fail_status(code, &det);
            return result;
        }
        if (plan->single != 0) {
            ((float *)mxGetData(result))[i] = (float)value;
        } else {
            ((double *)mxGetData(result))[i] = value;
        }
    }
    return result;
}

static void call_function(const rm_mex_entry *entry, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    rm_mex_plan plan;
    if ((size_t)(nrhs - 1) != entry->nargs) {
        fail_invalid("wrong number of arguments for this function");
        return;
    }
    if (entry->nargs == 0U) {
        fail_invalid("a function without arguments is not bound");
        return;
    }
    const int bad = make_plan(entry->nargs, &prhs[1], &plan);
    if (bad == 1) {
        fail_invalid("arguments must be real arrays of class double or single");
    } else if (bad == 2) {
        fail_invalid("array arguments must have the same size, or be scalars");
    } else {
        plhs[0] = run(entry, &prhs[1], &plan);
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    (void)nlhs;
    if (nrhs < 1 || mxIsChar(prhs[0]) == 0) {
        fail_invalid("the first argument must be a command or function name");
        return;
    }
    const char *name = mxArrayToString(prhs[0]);
    if (name == NULL) {
        fail_invalid("the first argument must be a command or function name");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_diamond_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = function_names();
        return;
    }
    const rm_mex_entry *entry = find_entry(name);
    if (entry == NULL) {
        fail_invalid("unknown function name");
        return;
    }
    call_function(entry, nrhs, prhs, plhs);
}
