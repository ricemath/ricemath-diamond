      *> Distance of two Pauli channels of one qubit, then a call with a bad input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEMO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDIAMOND.
       01  P-LIST.
           05  P                      COMP-2 OCCURS 4.
       01  Q-LIST.
           05  Q                      COMP-2 OCCURS 4.
       01  N                          BINARY-C-LONG UNSIGNED.
       01  LEN                        BINARY-C-LONG UNSIGNED.
       01  DIST                       COMP-2.
       01  SHOWN                      PIC 9.999999.
       01  STATUS-CODE                BINARY-LONG.
       01  WEIGHT-P                   COMP-2.
       01  WEIGHT-Q                   COMP-2.
       PROCEDURE DIVISION.
       MAIN.
      *> Chances of the Pauli operations I, X, Y, Z of two noise models.
           MOVE 0.7 TO P(1) MOVE 0.1 TO P(2) MOVE 0.1 TO P(3)
           MOVE 0.1 TO P(4)
           MOVE 0.9 TO Q(1) MOVE 0.1 TO Q(2) MOVE 0.0 TO Q(3)
           MOVE 0.0 TO Q(4)
           MOVE 1 TO N
           MOVE 4 TO LEN
           CALL STATIC "rm_diamond_pauli_channel_diamond" USING
               BY VALUE N BY REFERENCE P(1) BY VALUE LEN
               BY REFERENCE Q(1) BY VALUE LEN BY REFERENCE DIST
               BY REFERENCE RM-DIAMOND-ERROR-DETAIL
               RETURNING STATUS-CODE
           IF STATUS-CODE NOT = RM-DIAMOND-OK
               DISPLAY "unexpected error"
               STOP RUN RETURNING 1
           END-IF
           COMPUTE SHOWN ROUNDED = DIST
           DISPLAY "distance: " SHOWN
      *> A dimension above 16 is rejected. The program goes on.
           MOVE 17 TO N
           MOVE 0.2 TO WEIGHT-P
           MOVE 0.5 TO WEIGHT-Q
           CALL STATIC "rm_diamond_depolarizing_diamond" USING
               BY VALUE N BY VALUE WEIGHT-P BY VALUE WEIGHT-Q
               BY REFERENCE DIST BY REFERENCE RM-DIAMOND-ERROR-DETAIL
               RETURNING STATUS-CODE
           INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
           INSPECT RM-DETAIL-REASON REPLACING ALL X"00" BY SPACE
           IF FUNCTION MOD(STATUS-CODE 256) = RM-DIAMOND-INVALID-INPUT
               DISPLAY "kind:     invalid_input"
           END-IF
           DISPLAY "argument: " FUNCTION TRIM(RM-DETAIL-FIELD)
           DISPLAY "reason:   " FUNCTION TRIM(RM-DETAIL-REASON)
           STOP RUN.
