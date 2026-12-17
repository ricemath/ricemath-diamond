      *> Constants, status codes and structs of capi/include/ricemath_diamond.h.
      *> Free format. Copy this book into WORKING-STORAGE.
      *> A size_t is BINARY-C-LONG UNSIGNED; an int32_t is BINARY-LONG;
      *> a uint32_t is BINARY-LONG UNSIGNED; a double is COMP-2; a float is COMP-1.
       78  RM-DIAMOND-OK              VALUE 0.
       78  RM-DIAMOND-INVALID-INPUT   VALUE 1.
       78  RM-DIAMOND-NO-VALUE        VALUE 2.
       78  RM-DIAMOND-NULL-POINTER    VALUE 3.
       78  RM-DIAMOND-PANIC           VALUE 4.
       78  RM-DIAMOND-UNKNOWN-ERROR   VALUE 5.
       78  RM-DIAMOND-MAX-DIM         VALUE 16.
       78  RM-DIAMOND-MAX-ENTRIES     VALUE 256.
       78  RM-DIAMOND-DETAIL-EXPECTED       VALUE 1.
       78  RM-DIAMOND-DETAIL-FOUND          VALUE 2.
       78  RM-DIAMOND-DETAIL-INDEX          VALUE 4.
       78  RM-DIAMOND-DETAIL-EXPECTED-VALUE VALUE 8.
       78  RM-DIAMOND-DETAIL-FOUND-VALUE    VALUE 16.
      *> struct rm_diamond_complex (one entry of a complex matrix)
       01  RM-DIAMOND-COMPLEX.
           05  RM-RE                  COMP-2.
           05  RM-IM                  COMP-2.
      *> struct rm_diamond_complex_f32
       01  RM-DIAMOND-COMPLEX-F32.
           05  RM-RE-F32              COMP-1.
           05  RM-IM-F32              COMP-1.
      *> struct rm_diamond_bounds
       01  RM-DIAMOND-BOUNDS.
           05  RM-LOWER               COMP-2.
           05  RM-UPPER               COMP-2.
      *> struct rm_diamond_bounds_f32
       01  RM-DIAMOND-BOUNDS-F32.
           05  RM-LOWER-F32           COMP-1.
           05  RM-UPPER-F32           COMP-1.
      *> struct rm_diamond_error_detail (C layout)
       01  RM-DIAMOND-ERROR-DETAIL.
           05  RM-DETAIL-CODE         BINARY-LONG.
           05  RM-DETAIL-SET          BINARY-LONG UNSIGNED.
           05  RM-DETAIL-EXPECTED     BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-FOUND        BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-INDEX        BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-EXPECTED-VALUE COMP-2.
           05  RM-DETAIL-FOUND-VALUE  COMP-2.
           05  RM-DETAIL-FIELD        PIC X(32).
           05  RM-DETAIL-REASON       PIC X(128).
