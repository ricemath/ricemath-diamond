      *> Replays the rows of one file of tests/data/ (binary64) for the 14 functions that
      *> the first COBOL test does not cover. Value rows must agree with the reference
      *> within k * eps * scale; error rows must give the status and the argument name.
      *> Rows with nan or inf in the arguments are counted and skipped (COBOL has no
      *> literal for them). Run with: cobol/run_tests.sh. The path is the first argument.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTIONS.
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
       01  F-FN                       PIC X(50).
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
       01  CP                         BINARY-LONG UNSIGNED.
       01  CPO                        BINARY-LONG UNSIGNED.
       01  SKIPPED                    BINARY-LONG VALUE 0.
       01  NANCNT                     BINARY-LONG.
       01  IV-I                       BINARY-LONG.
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
           DISPLAY FUNCTION TRIM(TSV-PATH) " rows: " ROWS
               " error rows: " ERRROWS " skipped (nan, inf): " SKIPPED
               " failures: " FAILS
           IF ROWS = 0 OR FAILS NOT = 0
               DISPLAY "FUNCTIONS FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "FUNCTIONS OK"
           END-IF
           STOP RUN.
       ONE-LINE.
           IF TSV-LINE(1:1) = "#" OR TSV-LINE(1:9) = "function" & X"09"
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F-FN F-VAR F-CASE F-INTS F-ARGS F-ERR F-O
               F-SCALE F-K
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
           PERFORM VARYING IV-I FROM 1 BY 1 UNTIL IV-I > 4
               MOVE 0 TO IV(IV-I)
           END-PERFORM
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
           MOVE 0 TO LA LB OB
           EVALUATE F-FN
           WHEN "schatten_norm"
               IF NA > 0 MOVE A(NA) TO PRIOR END-IF
               IF NA > 0 COMPUTE LA = (NA - 1) / 2 END-IF
               CALL STATIC "rm_diamond_schatten_norm" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY VALUE PRIOR BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "state_fidelity"
               COMPUTE LA = NA / 4
               MOVE LA TO LB
               COMPUTE OB = 2 * LA + 1
               CALL STATIC "rm_diamond_state_fidelity" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE A(OB) BY VALUE LB BY REFERENCE Y(1)
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "weyl_channel_diamond"
               COMPUTE LA = NA / 2
               MOVE LA TO LB
               COMPUTE OB = LA + 1
               CALL STATIC "rm_diamond_weyl_channel_diamond" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE A(OB) BY VALUE LB BY REFERENCE Y(1)
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "dephasing_diamond"
               MOVE A(1) TO PA
               MOVE A(2) TO PB
               CALL STATIC "rm_diamond_dephasing_diamond" USING
                   BY VALUE D1 BY VALUE PA BY VALUE PB
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "weyl_channel_choi"
               MOVE NA TO LA
               COMPUTE LO = FUNCTION MIN(D1 ** 4 1500)
               IF F-VAR(1:5) = "short" SUBTRACT 1 FROM LO END-IF
               CALL STATIC "rm_diamond_weyl_channel_choi" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY VALUE LO BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "pauli_transfer_matrix"
               COMPUTE LA = NA / 2
               COMPUTE LO = FUNCTION MIN(16 ** D1 3000)
               CALL STATIC "rm_diamond_pauli_transfer_matrix" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY VALUE LO BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "process_fidelity"
               COMPUTE LA = NA / 2
               CALL STATIC "rm_diamond_process_fidelity" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "unitarity"
               COMPUTE LA = NA / 2
               CALL STATIC "rm_diamond_unitarity" USING
                   BY VALUE D1 BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "unitary_diamond_copies_from_phases"
               MOVE D1 TO CP
               MOVE NA TO LA
               CALL STATIC "rm_diamond_unitary_diamond_copies_from_phases"
                   USING BY REFERENCE A(1) BY VALUE LA BY VALUE CP
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "unitary_discrimination_copies_from_phases"
               MOVE D1 TO CP
               MOVE A(1) TO PRIOR
               IF NA > 0 COMPUTE LA = NA - 1 END-IF
               CALL STATIC
                   "rm_diamond_unitary_discrimination_copies_from_phases"
                   USING BY VALUE PRIOR BY REFERENCE A(2) BY VALUE LA
                   BY VALUE CP BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "copies_for_perfect_discrimination"
               MOVE NA TO LA
               MOVE 0 TO CPO
               CALL STATIC "rm_diamond_copies_for_perfect_discrimination"
                   USING BY REFERENCE A(1) BY VALUE LA
                   BY REFERENCE CPO BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
               MOVE CPO TO Y(1)
           WHEN "pauli_channel_discrimination"
               MOVE A(1) TO PRIOR
               IF NA > 0 COMPUTE LA = (NA - 1) / 2 END-IF
               IF NA > 0 COMPUTE LB = NA - 1 - LA END-IF
               COMPUTE OB = LA + 2
               CALL STATIC "rm_diamond_pauli_channel_discrimination"
                   USING BY VALUE PRIOR BY VALUE D1 BY REFERENCE A(2)
                   BY VALUE LA BY REFERENCE A(OB) BY VALUE LB
                   BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "depolarizing_discrimination"
               MOVE A(1) TO PRIOR
               MOVE A(2) TO PA
               MOVE A(3) TO PB
               CALL STATIC "rm_diamond_depolarizing_discrimination"
                   USING BY VALUE PRIOR BY VALUE D1 BY VALUE PA
                   BY VALUE PB BY REFERENCE Y(1) BY REFERENCE
                   RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN "qubit_ptm_discrimination"
               MOVE A(1) TO PRIOR
               IF NA > 0 COMPUTE LA = FUNCTION MIN(NA - 1 3) END-IF
               IF NA > 0 COMPUTE LB = NA - 1 - LA END-IF
               COMPUTE OB = LA + 2
               CALL STATIC "rm_diamond_qubit_ptm_discrimination" USING
                   BY VALUE PRIOR BY REFERENCE A(2) BY VALUE LA
                   BY REFERENCE A(OB) BY VALUE LB BY REFERENCE Y(1)
                   BY REFERENCE RM-DIAMOND-ERROR-DETAIL RETURNING ST
           WHEN OTHER
               DISPLAY "unknown function " F-FN
               ADD 1 TO FAILS
               MOVE 0 TO ST
           END-EVALUATE.
       CHECK-ROW.
           IF F-ERR NOT = "-"
               ADD 1 TO ERRROWS
               EVALUATE TRUE
               WHEN F-ERR(1:12) = "InvalidInput"
                   MOVE 1 TO KIND
               WHEN F-ERR(1:7) = "NoValue"
                   MOVE 2 TO KIND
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
