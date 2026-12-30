      *> Replays every row of tests/fixtures/values.tsv (binary64) through the
      *> C library of capi/. Each row is called with CALL; a value row must agree
      *> with the oracle within k * eps * scale, an error row must give a status.
      *> Run with: cobol/run_tests.sh. The path of the file is the first argument.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC TSV-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  TSV.
       01  TSV-LINE                   PIC X(30000).
       WORKING-STORAGE SECTION.
       COPY RMDIAMOND.
       01  TSV-PATH                   PIC X(256).
       01  F-FN                       PIC X(40).
       01  F-VAR                      PIC X(10).
       01  F-CASE                     PIC X(40).
       01  F-INTS                     PIC X(40).
       01  F-ARGS                     PIC X(25000).
       01  F-ERR                      PIC X(60).
       01  F-O                        PIC X(25000).
       01  F-SCALE                    PIC X(40).
       01  F-K                        PIC X(20).
       01  TOKEN                      PIC X(60).
       01  PTR                        BINARY-LONG.
       01  ARGS.
           05  A                      COMP-2 OCCURS 3000.
       01  OUTV.
           05  Y                      COMP-2 OCCURS 3000.
       01  ORA.
           05  O                      COMP-2 OCCURS 3000.
       01  IV                         BINARY-LONG OCCURS 4.
       01  NA                         BINARY-LONG.
       01  NOV                         BINARY-LONG.
       01  NI                         BINARY-LONG.
       01  I                          BINARY-LONG.
       01  ROWS                       BINARY-LONG VALUE 0.
       01  FAILS                      BINARY-LONG VALUE 0.
       01  ERRROWS                    BINARY-LONG VALUE 0.
       01  ST                         BINARY-LONG.
       01  KIND                       BINARY-LONG.
       01  WANT                       PIC X(60).
       01  SCALE-V                    COMP-2.
       01  K-V                        COMP-2.
       01  EPS                        COMP-2 VALUE 2.220446049250313E-16.
       01  DIFF                       COMP-2.
       01  BOUND                      COMP-2.
       01  T                          COMP-2.
       01  EOF-FLAG                   PIC X VALUE "N".
       01  D1                         BINARY-C-LONG UNSIGNED.
       01  D2                         BINARY-C-LONG UNSIGNED.
       01  LA                         BINARY-C-LONG UNSIGNED.
       01  LB                         BINARY-C-LONG UNSIGNED.
       01  LO                         BINARY-C-LONG UNSIGNED.
       01  LV                         BINARY-C-LONG UNSIGNED.
       01  OB                         BINARY-LONG.
       01  OC                         BINARY-LONG.
       01  PRIOR                      COMP-2.
       01  PA                         COMP-2.
       01  PB                         COMP-2.
       01  SKIPPED                    BINARY-LONG VALUE 0.
       01  NANCNT                     BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT TSV-PATH FROM COMMAND-LINE
           OPEN INPUT TSV
           PERFORM UNTIL EOF-FLAG = "Y"
               READ TSV
                   AT END MOVE "Y" TO EOF-FLAG
                   NOT AT END PERFORM ONE-LINE
               END-READ
           END-PERFORM
           CLOSE TSV
           DISPLAY "rows: " ROWS " error rows: " ERRROWS
               " skipped (nan, inf): " SKIPPED " failures: " FAILS
           IF ROWS = 0 OR FAILS NOT = 0
               DISPLAY "REPLAY FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "REPLAY OK"
           END-IF
           STOP RUN.
       ONE-LINE.
           IF TSV-LINE(1:1) = "#" OR TSV-LINE(1:9) = "function" & X"09"
               EXIT PARAGRAPH
           END-IF
           UNSTRING TSV-LINE DELIMITED BY X"09" INTO F-FN F-VAR F-CASE
               F-INTS F-ARGS F-ERR F-O F-SCALE F-K
           MOVE 0 TO NANCNT
           INSPECT F-ARGS TALLYING NANCNT FOR ALL "nan" ALL "inf"
           IF NANCNT > 0
               ADD 1 TO SKIPPED
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO ROWS
           PERFORM PARSE-FIELDS
           MOVE 0 TO OB
           PERFORM CALL-ROW
           PERFORM CHECK-ROW.
       PARSE-FIELDS.
           MOVE 0 TO NI
           IF F-INTS NOT = "-"
               MOVE 1 TO PTR
               PERFORM UNTIL PTR > 40 OR F-INTS(PTR:1) = SPACE
                   MOVE SPACES TO TOKEN
                   UNSTRING F-INTS DELIMITED BY ";" OR SPACE
                       INTO TOKEN WITH POINTER PTR
                   ADD 1 TO NI
                   COMPUTE IV(NI) = FUNCTION NUMVAL(TOKEN)
               END-PERFORM
           END-IF
           MOVE 0 TO NA
           IF F-ARGS NOT = "-"
               MOVE 1 TO PTR
               PERFORM UNTIL PTR > 25000 OR F-ARGS(PTR:1) = SPACE
                   MOVE SPACES TO TOKEN
                   UNSTRING F-ARGS DELIMITED BY ";" OR SPACE
                       INTO TOKEN WITH POINTER PTR
                   ADD 1 TO NA
                   COMPUTE A(NA) = FUNCTION NUMVAL-F(TOKEN)
               END-PERFORM
           END-IF
           MOVE 0 TO NOV
           IF F-ERR = "-"
               MOVE 1 TO PTR
               PERFORM UNTIL PTR > 25000 OR F-O(PTR:1) = SPACE
                   MOVE SPACES TO TOKEN
                   UNSTRING F-O DELIMITED BY ";" OR SPACE
                       INTO TOKEN WITH POINTER PTR
                   ADD 1 TO NOV
                   COMPUTE O(NOV) = FUNCTION NUMVAL-F(TOKEN)
               END-PERFORM
           END-IF
           COMPUTE SCALE-V = FUNCTION NUMVAL-F(F-SCALE)
           COMPUTE K-V = FUNCTION NUMVAL(F-K)
           MOVE IV(1) TO D1
           MOVE IV(2) TO D2
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3000
               MOVE 0 TO Y(I)
           END-PERFORM.
       CALL-ROW.
      *> Sizes. LA is the length in entries of the first array, LB of the second.
           COMPUTE LO = NOV / 2
           IF NOV = 0 MOVE 256 TO LO END-IF
           EVALUATE F-FN
           WHEN "pauli_diagonal_diamond"
               MOVE NA TO LA
               CALL STATIC "rm_diamond_pauli_diagonal_diamond" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "pauli_channel_diamond"
               COMPUTE LA = 2 ** (2 * FUNCTION MIN(D1 4))
               IF LA > NA MOVE NA TO LA END-IF
               COMPUTE LB = NA - LA
               COMPUTE OB = LA + 1
               CALL STATIC "rm_diamond_pauli_channel_diamond" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE A(OB) BY VALUE LB BY REFERENCE Y(1)
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "qubit_ptm_diamond"
               MOVE 3 TO LA
               IF LA > NA MOVE NA TO LA END-IF
               COMPUTE LB = NA - LA
               COMPUTE OB = LA + 1
               CALL STATIC "rm_diamond_qubit_ptm_diamond" USING
                   BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE A(OB) BY VALUE LB BY REFERENCE Y(1)
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "depolarizing_diamond"
               MOVE A(1) TO PA
               MOVE A(2) TO PB
               CALL STATIC "rm_diamond_depolarizing_diamond" USING
                   BY VALUE D1 BY VALUE PA BY VALUE PB
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "unitary_diamond_from_phases"
               MOVE NA TO LA
               CALL STATIC "rm_diamond_unitary_diamond_from_phases"
                   USING BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "unitary_diamond_qubit"
               COMPUTE LA = FUNCTION MIN(NA 8) / 2
               COMPUTE LB = (NA - 2 * LA) / 2
               COMPUTE OB = 2 * LA + 1
               CALL STATIC "rm_diamond_unitary_diamond_qubit" USING
                   BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE A(OB) BY VALUE LB BY REFERENCE Y(1)
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "unitary_discrimination_from_phases"
               MOVE A(1) TO PRIOR
               COMPUTE LA = NA - 1
               CALL STATIC
                   "rm_diamond_unitary_discrimination_from_phases"
                   USING BY VALUE PRIOR BY REFERENCE A(2) BY VALUE LA
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "unitary_discrimination_qubit"
               MOVE A(1) TO PRIOR
               COMPUTE LA = FUNCTION MIN(NA - 1 8) / 2
               COMPUTE LB = (NA - 1 - 2 * LA) / 2
               COMPUTE OB = 2 * LA + 2
               CALL STATIC "rm_diamond_unitary_discrimination_qubit"
                   USING BY VALUE PRIOR BY REFERENCE A(2) BY VALUE LA
                   BY REFERENCE A(OB) BY VALUE LB BY REFERENCE Y(1)
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "hermitian_eigenvalues"
               COMPUTE LA = NA / 2
               MOVE FUNCTION MIN(D1 16) TO LV
               CALL STATIC "rm_diamond_hermitian_eigenvalues" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY VALUE LV BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "hermitian_eigen"
               COMPUTE LA = NA / 2
               MOVE FUNCTION MIN(D1 16) TO LV
               COMPUTE LO = LV * LV
               COMPUTE OB = 17
               CALL STATIC "rm_diamond_hermitian_eigen" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY VALUE LV BY REFERENCE Y(OB)
                   BY VALUE LO BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "psd_sqrt"
               COMPUTE LA = NA / 2
               COMPUTE LO = FUNCTION MIN(D1 16) ** 2
               CALL STATIC "rm_diamond_psd_sqrt" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY VALUE LO BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "trace_norm"
               COMPUTE LA = NA / 2
               CALL STATIC "rm_diamond_trace_norm" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "operator_norm"
               COMPUTE LA = NA / 2
               CALL STATIC "rm_diamond_operator_norm" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "helstrom_success"
               MOVE A(1) TO PRIOR
               COMPUTE LA = D1 * D1
               IF 2 * LA > NA - 1 COMPUTE LA = (NA - 1) / 2 END-IF
               COMPUTE LB = (NA - 1 - 2 * LA) / 2
               COMPUTE OB = 2 * LA + 2
               CALL STATIC "rm_diamond_helstrom_success" USING
                   BY VALUE D1 BY VALUE PRIOR BY REFERENCE A(2)
                   BY VALUE LA BY REFERENCE A(OB) BY VALUE LB
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "choi_from_kraus"
               COMPUTE LA = NA / 2
               COMPUTE LO = (D1 * D2) ** 2
               CALL STATIC "rm_diamond_choi_from_kraus" USING
                   BY VALUE D1 BY VALUE D2 BY REFERENCE A(1)
                   BY VALUE LA BY REFERENCE Y(1) BY VALUE LO
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "choi_of_unitary"
               COMPUTE LA = NA / 2
               COMPUTE LO = D1 ** 4
               CALL STATIC "rm_diamond_choi_of_unitary" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY VALUE LO BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "choi_output_trace"
               COMPUTE LA = NA / 2
               COMPUTE LO = D1 * D1
               CALL STATIC "rm_diamond_choi_output_trace" USING
                   BY VALUE D1 BY VALUE D2 BY REFERENCE A(1)
                   BY VALUE LA BY REFERENCE Y(1) BY VALUE LO
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "diamond_bounds"
               COMPUTE LA = NA / 2
               CALL STATIC "rm_diamond_diamond_bounds" USING
                   BY VALUE D1 BY VALUE D2 BY REFERENCE A(1)
                   BY VALUE LA BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "diamond_distance_bounds"
               PERFORM SPLIT-TWO
               CALL STATIC "rm_diamond_diamond_distance_bounds" USING
                   BY VALUE D1 BY VALUE D2 BY REFERENCE A(1)
                   BY VALUE LA BY REFERENCE A(OB) BY VALUE LB
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "diamond_lower_at"
               PERFORM SPLIT-TWO
               CALL STATIC "rm_diamond_diamond_lower_at" USING
                   BY VALUE D1 BY VALUE D2 BY REFERENCE A(1)
                   BY VALUE LA BY REFERENCE A(OB) BY VALUE LB
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "diamond_lower_product"
               PERFORM SPLIT-TWO
               CALL STATIC "rm_diamond_diamond_lower_product" USING
                   BY VALUE D1 BY VALUE D2 BY REFERENCE A(1)
                   BY VALUE LA BY REFERENCE A(OB) BY VALUE LB
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "pauli_twirl"
               COMPUTE LA = NA / 2
               MOVE 256 TO LO
               CALL STATIC "rm_diamond_pauli_twirl" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY VALUE LO BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "average_gate_fidelity"
               COMPUTE LA = NA / 2
               CALL STATIC "rm_diamond_average_gate_fidelity" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN OTHER
               DISPLAY "unknown function " F-FN
               ADD 1 TO FAILS
               MOVE 0 TO ST
           END-EVALUATE.
       SPLIT-TWO.
      *> d_in * d_in * d_out * d_out entries come first, the rest second.
           COMPUTE LA = (D1 * D2) ** 2
           IF 2 * LA > NA COMPUTE LA = NA / 2 END-IF
           COMPUTE LB = (NA - 2 * LA) / 2
           COMPUTE OB = 2 * LA + 1.
       CHECK-ROW.
           IF F-ERR NOT = "-"
               ADD 1 TO ERRROWS
               EVALUATE TRUE
               WHEN F-ERR(1:12) = "InvalidInput"
                   MOVE 1 TO KIND
               WHEN OTHER
                   MOVE 2 TO KIND
               END-EVALUATE
               IF FUNCTION MOD(ST 256) NOT = KIND
                   PERFORM FAIL-ROW
                   DISPLAY "  expected " F-ERR " got status " ST
               ELSE
                   IF KIND = 1
                       MOVE SPACES TO WANT
                       MOVE F-ERR(14:) TO WANT
                       INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
                       IF RM-DETAIL-FIELD(1:20) NOT = WANT(1:20)
                           PERFORM FAIL-ROW
                           DISPLAY "  argument " RM-DETAIL-FIELD(1:20)
                               " expected " WANT(1:20)
                       END-IF
                   END-IF
               END-IF
           ELSE
               IF ST NOT = 0
                   PERFORM FAIL-ROW
                   DISPLAY "  status " ST
               ELSE
                   COMPUTE BOUND = K-V * EPS * SCALE-V
                   MOVE 0 TO DIFF
                   PERFORM VARYING I FROM 1 BY 1 UNTIL I > NOV
                       COMPUTE T = FUNCTION ABS(Y(I) - O(I))
                       IF T > DIFF MOVE T TO DIFF END-IF
                   END-PERFORM
                   IF DIFF > BOUND
                       PERFORM FAIL-ROW
                       DISPLAY "  error " DIFF " bound " BOUND
                   END-IF
               END-IF
           END-IF.
       FAIL-ROW.
           ADD 1 TO FAILS
           DISPLAY "FAIL " FUNCTION TRIM(F-FN) " "
               FUNCTION TRIM(F-CASE) " ints " FUNCTION TRIM(F-INTS).
