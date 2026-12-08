/**
 * JavaScript wrapper of the WebAssembly module of ricemath-diamond.
 * The wrapper computes nothing: every number comes from the module.
 * @module diamond
 */

/** Status kinds of the C library, and the status of a wrong call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NULL_POINTER: 3,
  PANIC: 4,
  UNKNOWN_ERROR: 5,
  BAD_CALL: 100,
});

const CODE_NAMES = ['ok', 'invalid_input', 'no_value', 'null_pointer', 'panic', 'unknown_error'];
const DETAIL_FIELD = 48;
const DETAIL_REASON = 80;

/** Error of a call: a non-zero status of the module. */
export class DiamondError extends Error {
  /**
   * @param {number} status code of the C library (kind + 256 * argument position) or 100
   * @param {string} input core name of the argument (detail field), empty when none
   * @param {string} reason reason text of the detail record
   */
  constructor(status, input, reason) {
    super(reason === '' ? `status ${status}` : `status ${status}: ${reason}`);
    this.name = 'DiamondError';
    /** @type {number} */
    this.status = status;
    /** @type {string} */
    this.code = status === STATUS.BAD_CALL ? 'bad_call' : (CODE_NAMES[status & 255] ?? 'unknown_status');
    /** @type {string} */
    this.input = input;
    /** @type {string} */
    this.reason = reason;
  }
}

/**
 * Members: [member, function name, argument names, result shape].
 * Shape v: one number; l: a Float64Array; b: a frozen object { lower, upper }.
 * Arguments are numbers or arrays of numbers; they are written flat, in order
 * (counts and length prefixes included, see docs/wasm.md).
 */
const TABLE = [
  ['pauliDiagonalDiamond', 'pauli_diagonal_diamond', 'n c', 'v'],
  ['pauliChannelDiamond', 'pauli_channel_diamond', 'n p q', 'v'],
  ['qubitPtmDiamond', 'qubit_ptm_diamond', 'a b', 'v'],
  ['depolarizingDiamond', 'depolarizing_diamond', 'd p q', 'v'],
  ['unitaryDiamondFromPhases', 'unitary_diamond_from_phases', 'phases', 'v'],
  ['unitaryDiamondQubit', 'unitary_diamond_qubit', 'u v', 'v'],
  ['unitaryDiscriminationFromPhases', 'unitary_discrimination_from_phases', 'prior phases', 'v'],
  ['unitaryDiscriminationQubit', 'unitary_discrimination_qubit', 'prior u v', 'v'],
  ['hermitianEigenvalues', 'hermitian_eigenvalues', 'd a', 'l'],
  ['hermitianEigen', 'hermitian_eigen', 'd a', 'l'],
  ['psdSqrt', 'psd_sqrt', 'd a', 'l'],
  ['traceNorm', 'trace_norm', 'd a', 'v'],
  ['operatorNorm', 'operator_norm', 'd a', 'v'],
  ['helstromSuccess', 'helstrom_success', 'd prior rho sigma', 'v'],
  ['choiFromKraus', 'choi_from_kraus', 'd_in d_out kraus', 'l'],
  ['choiOfUnitary', 'choi_of_unitary', 'd u', 'l'],
  ['choiOutputTrace', 'choi_output_trace', 'd_in d_out j', 'l'],
  ['diamondBounds', 'diamond_bounds', 'd_in d_out j', 'b'],
  ['diamondDistanceBounds', 'diamond_distance_bounds', 'd_in d_out j1 j2', 'b'],
  ['diamondLowerAt', 'diamond_lower_at', 'd_in d_out j sigma', 'v'],
  ['diamondLowerProduct', 'diamond_lower_product', 'd_in d_out j ket', 'v'],
  ['pauliTwirl', 'pauli_twirl', 'n j', 'l'],
  ['averageGateFidelity', 'average_gate_fidelity', 'd j', 'v'],
  ['schattenNorm', 'schatten_norm', 'd p a', 'v'],
  ['stateFidelity', 'state_fidelity', 'd rho sigma', 'v'],
  ['weylChannelDiamond', 'weyl_channel_diamond', 'd p q', 'v'],
  ['dephasingDiamond', 'dephasing_diamond', 'd p q', 'v'],
  ['weylChannelChoi', 'weyl_channel_choi', 'd p', 'l'],
  ['pauliTransferMatrix', 'pauli_transfer_matrix', 'n j', 'l'],
  ['processFidelity', 'process_fidelity', 'd j', 'v'],
  ['unitarity', 'unitarity', 'n j', 'v'],
  ['unitaryDiamondCopiesFromPhases', 'unitary_diamond_copies_from_phases', 'copies phases', 'v'],
  ['unitaryDiscriminationCopiesFromPhases', 'unitary_discrimination_copies_from_phases', 'prior copies phases', 'v'],
  ['copiesForPerfectDiscrimination', 'copies_for_perfect_discrimination', 'phases', 'v'],
  ['pauliChannelDiscrimination', 'pauli_channel_discrimination', 'prior n p q', 'v'],
  ['depolarizingDiscrimination', 'depolarizing_discrimination', 'prior d p q', 'v'],
  ['qubitPtmDiscrimination', 'qubit_ptm_discrimination', 'prior a b', 'v'],
];

/** @param {Uint8Array} bytes @param {number} at */
function cstring(bytes, at) {
  let end = at;
  while (bytes[end] !== 0) end += 1;
  return new TextDecoder().decode(bytes.subarray(at, end));
}

/** @param {WebAssembly.Exports} x @param {string} call @param {string[]} names */
function precision(x, call, names) {
  const mem = () => /** @type {WebAssembly.Memory} */ (x.memory);
  const fn = (/** @type {string} */ n) => /** @type {Function} */ (x[n]);
  const flat = (/** @type {unknown[]} */ list) => list.flat(Infinity);
  const run = (/** @type {string} */ name, /** @type {unknown[]} */ args) => {
    const number = names.indexOf(name);
    if (number < 0) throw new DiamondError(STATUS.BAD_CALL, '', `unknown function ${name}`);
    const values = flat(args);
    const at = fn('rm_diamond_wasm_args')(values.length);
    if (at === 0) throw new DiamondError(STATUS.BAD_CALL, '', 'too many values');
    new Float64Array(mem().buffer, at, values.length).set(values.map(Number));
    const status = fn(call)(number);
    // The memory can grow in a call: make the views after it.
    const bytes = new Uint8Array(mem().buffer);
    if (status !== 0) {
      const p = fn('rm_diamond_wasm_error_ptr')();
      const set = status === STATUS.BAD_CALL;
      throw new DiamondError(
        status,
        set ? '' : cstring(bytes, p + DETAIL_FIELD),
        set ? '' : cstring(bytes, p + DETAIL_REASON),
      );
    }
    const len = fn('rm_diamond_wasm_result_len')();
    const ptr = fn('rm_diamond_wasm_result_ptr')();
    return new Float64Array(mem().buffer.slice(ptr, ptr + 8 * len));
  };
  /** @type {{ call(name: string, args: unknown[]): Float64Array } & Record<string, Function>} */
  const api = {
    /** @param {string} name @param {unknown[]} args */
    call(name, args) {
      return run(name, args);
    },
  };
  for (const [member, name, , shape] of TABLE) {
    /** @param {...unknown} args */
    api[member] = (...args) => {
      const r = run(name, args);
      if (shape === 'v') return r[0];
      if (shape === 'b') return Object.freeze({ lower: r[0], upper: r[1] });
      return r;
    };
  }
  return Object.freeze(api);
}

/** File name of the module packaged next to this file (see wasm/build-npm.sh). */
const PACKAGED = 'ricemath_diamond_wasm.wasm';

/**
 * Bytes of the packaged module: read from disk for a file: URL (Node), fetched otherwise (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED, import.meta.url);
  if (url.protocol === 'file:') {
    // Names in variables: the wrapper has no Node type declarations and no bundler should follow them.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new DiamondError(STATUS.BAD_CALL, '', `cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Load the module. With no argument, the module packaged next to this file is loaded.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  const given = source === undefined ? await packagedBytes() : source;
  const module = given instanceof WebAssembly.Module ? given : await WebAssembly.compile(/** @type {BufferSource} */ (given));
  const instance = await WebAssembly.instantiate(module, {});
  const x = instance.exports;
  const mem = () => new Uint8Array(/** @type {WebAssembly.Memory} */ (x.memory).buffer);
  const text = (/** @type {number} */ p) => cstring(mem(), p);
  const count = /** @type {Function} */ (x.rm_diamond_wasm_function_count)();
  const functionNames = [];
  for (let i = 0; i < count; i += 1) {
    functionNames.push(text(/** @type {Function} */ (x.rm_diamond_wasm_function_name)(i)));
  }
  Object.freeze(functionNames);
  return Object.freeze({
    version: text(/** @type {Function} */ (x.rm_diamond_wasm_version)()),
    exports: x,
    functionNames,
    f64: precision(x, 'rm_diamond_wasm_call', functionNames),
    f32: precision(x, 'rm_diamond_wasm_call_f32', functionNames),
  });
}
