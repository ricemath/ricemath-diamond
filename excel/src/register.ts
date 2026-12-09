import { load } from "../../wasm/js/diamond.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = {
  CHOI_FROM_KRAUS: functions.choi_from_kraus,
  CHOI_OF_UNITARY: functions.choi_of_unitary,
  CHOI_OUTPUT_TRACE: functions.choi_output_trace,
  HERMITIAN_EIGENVALUES: functions.hermitian_eigenvalues,
  HERMITIAN_EIGEN: functions.hermitian_eigen,
  PSD_SQRT: functions.psd_sqrt,
  DIAMOND_BOUNDS: functions.diamond_bounds,
  DIAMOND_DISTANCE_BOUNDS: functions.diamond_distance_bounds,
  TRACE_NORM: functions.trace_norm,
  OPERATOR_NORM: functions.operator_norm,
  HELSTROM_SUCCESS: functions.helstrom_success,
  SCHATTEN_NORM: functions.schatten_norm,
  STATE_FIDELITY: functions.state_fidelity,
  PAULI_DIAGONAL_DIAMOND: functions.pauli_diagonal_diamond,
  PAULI_CHANNEL_DIAMOND: functions.pauli_channel_diamond,
  QUBIT_PTM_DIAMOND: functions.qubit_ptm_diamond,
  DEPOLARIZING_DIAMOND: functions.depolarizing_diamond,
  DEPHASING_DIAMOND: functions.dephasing_diamond,
  WEYL_CHANNEL_DIAMOND: functions.weyl_channel_diamond,
  WEYL_CHANNEL_CHOI: functions.weyl_channel_choi,
  PAULI_TWIRL: functions.pauli_twirl,
  AVERAGE_GATE_FIDELITY: functions.average_gate_fidelity,
  PAULI_TRANSFER_MATRIX: functions.pauli_transfer_matrix,
  PROCESS_FIDELITY: functions.process_fidelity,
  UNITARITY: functions.unitarity,
  UNITARY_DIAMOND_FROM_PHASES: functions.unitary_diamond_from_phases,
  UNITARY_DIAMOND_QUBIT: functions.unitary_diamond_qubit,
  UNITARY_DISCRIMINATION_FROM_PHASES: functions.unitary_discrimination_from_phases,
  UNITARY_DISCRIMINATION_QUBIT: functions.unitary_discrimination_qubit,
  UNITARY_DIAMOND_COPIES_FROM_PHASES: functions.unitary_diamond_copies_from_phases,
  UNITARY_DISCRIMINATION_COPIES_FROM_PHASES: functions.unitary_discrimination_copies_from_phases,
  COPIES_FOR_PERFECT_DISCRIMINATION: functions.copies_for_perfect_discrimination,
  PAULI_CHANNEL_DISCRIMINATION: functions.pauli_channel_discrimination,
  DEPOLARIZING_DISCRIMINATION: functions.depolarizing_discrimination,
  QUBIT_PTM_DISCRIMINATION: functions.qubit_ptm_discrimination,
  DIAMOND_LOWER_AT: functions.diamond_lower_at,
  DIAMOND_LOWER_PRODUCT: functions.diamond_lower_product,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_diamond_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load Diamond wasm: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
