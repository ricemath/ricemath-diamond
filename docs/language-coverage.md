# Language coverage

Each language folder gives the same functions as the C header `capi/include/ricemath_diamond.h`.
A function can have another spelling in a language (for example `_f32` is `Single` or `f`); the
check `tools/check_language_functions.py` knows these spellings. When a language cannot have a
function, the reason is in the table below. The functions that are not written yet are in
`tools/language_gaps.txt`; that list only becomes shorter.

| language | function | reason |
| --- | --- | --- |
| cobol | version | The function returns a C string pointer; the COBOL layer passes only numeric arrays and status codes, so the version is the one in the package file. |
| excel-xll | version | An XLL worksheet function is registered with a fixed number type; the version string of the library is shown by the add-in manager, not by a cell function. |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| python | *_ratio | the forms of this language come with its own task |
| python | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
