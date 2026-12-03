//go:build cgo

package diamondcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_diamond_capi.a -ldl -lpthread -lm
#include "ricemath_diamond.h"
*/
import "C"

import (
	"fmt"
	"strings"
	"unsafe"

	diamond "github.com/ricemath/ricemath-diamond-rust/go"
)

// pointer crosses the C boundary only for pointer-free real and complex slices.
// The ABI complex structs have the same two-field layout as diamond.Complex.
// Empty slices still need a non-null, aligned address under the C contract.
func pointer[U, T any](a []T) *U {
	if len(a) == 0 {
		a = make([]T, 1)
	}
	return (*U)(unsafe.Pointer(&a[0]))
}

func status(code C.int32_t, detail *C.rm_diamond_error_detail, names string) error {
	if code == 0 {
		return nil
	}
	name := C.GoString(&detail.field[0])
	reason := C.GoString(&detail.reason[0])
	if name == "" && code >= 256 {
		p := int(code)/256 - 1
		fields := strings.Split(names, ",")
		if p < len(fields) {
			name = fields[p]
		}
	}
	switch code & 255 {
	case C.RM_DIAMOND_INVALID_INPUT:
		return &diamond.InvalidInputError{Name: name, Reason: reason}
	case C.RM_DIAMOND_NO_VALUE:
		return &diamond.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("diamondcgo: status %d (%s): %s", int32(code), C.GoString(C.rm_diamond_error_kind_name(code)), reason)
	}
}

// PauliDiagonalDiamond calls the Rust pauli_diagonal_diamond function in float64.
func PauliDiagonalDiamond(n int, c []float64) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_pauli_diagonal_diamond(C.size_t(n), pointer[C.double](c), C.size_t(len(c)), &out, &detail), &detail, "n,c,c_len,out")
	return float64(out), err
}

// PauliDiagonalDiamondF32 calls the Rust pauli_diagonal_diamond function in float32.
func PauliDiagonalDiamondF32(n int, c []float32) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_pauli_diagonal_diamond_f32(C.size_t(n), pointer[C.float](c), C.size_t(len(c)), &out, &detail), &detail, "n,c,c_len,out")
	return float32(out), err
}

// PauliChannelDiamond calls the Rust pauli_channel_diamond function in float64.
func PauliChannelDiamond(n int, p []float64, q []float64) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_pauli_channel_diamond(C.size_t(n), pointer[C.double](p), C.size_t(len(p)), pointer[C.double](q), C.size_t(len(q)), &out, &detail), &detail, "n,p,p_len,q,q_len,out")
	return float64(out), err
}

// PauliChannelDiamondF32 calls the Rust pauli_channel_diamond function in float32.
func PauliChannelDiamondF32(n int, p []float32, q []float32) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_pauli_channel_diamond_f32(C.size_t(n), pointer[C.float](p), C.size_t(len(p)), pointer[C.float](q), C.size_t(len(q)), &out, &detail), &detail, "n,p,p_len,q,q_len,out")
	return float32(out), err
}

// QubitPtmDiamond calls the Rust qubit_ptm_diamond function in float64.
func QubitPtmDiamond(a []float64, b []float64) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_qubit_ptm_diamond(pointer[C.double](a), C.size_t(len(a)), pointer[C.double](b), C.size_t(len(b)), &out, &detail), &detail, "a,a_len,b,b_len,out")
	return float64(out), err
}

// QubitPtmDiamondF32 calls the Rust qubit_ptm_diamond function in float32.
func QubitPtmDiamondF32(a []float32, b []float32) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_qubit_ptm_diamond_f32(pointer[C.float](a), C.size_t(len(a)), pointer[C.float](b), C.size_t(len(b)), &out, &detail), &detail, "a,a_len,b,b_len,out")
	return float32(out), err
}

// DepolarizingDiamond calls the Rust depolarizing_diamond function in float64.
func DepolarizingDiamond(d int, p float64, q float64) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_depolarizing_diamond(C.size_t(d), C.double(p), C.double(q), &out, &detail), &detail, "d,p,q,out")
	return float64(out), err
}

// DepolarizingDiamondF32 calls the Rust depolarizing_diamond function in float32.
func DepolarizingDiamondF32(d int, p float32, q float32) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_depolarizing_diamond_f32(C.size_t(d), C.float(p), C.float(q), &out, &detail), &detail, "d,p,q,out")
	return float32(out), err
}

// UnitaryDiamondFromPhases calls the Rust unitary_diamond_from_phases function in float64.
func UnitaryDiamondFromPhases(phases []float64) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_unitary_diamond_from_phases(pointer[C.double](phases), C.size_t(len(phases)), &out, &detail), &detail, "phases,phases_len,out")
	return float64(out), err
}

// UnitaryDiamondFromPhasesF32 calls the Rust unitary_diamond_from_phases function in float32.
func UnitaryDiamondFromPhasesF32(phases []float32) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_unitary_diamond_from_phases_f32(pointer[C.float](phases), C.size_t(len(phases)), &out, &detail), &detail, "phases,phases_len,out")
	return float32(out), err
}

// UnitaryDiamondQubit calls the Rust unitary_diamond_qubit function in float64.
func UnitaryDiamondQubit(u []diamond.Complex[float64], v []diamond.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_unitary_diamond_qubit(pointer[C.rm_diamond_complex](u), C.size_t(len(u)), pointer[C.rm_diamond_complex](v), C.size_t(len(v)), &out, &detail), &detail, "u,u_len,v,v_len,out")
	return float64(out), err
}

// UnitaryDiamondQubitF32 calls the Rust unitary_diamond_qubit function in float32.
func UnitaryDiamondQubitF32(u []diamond.Complex[float32], v []diamond.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_unitary_diamond_qubit_f32(pointer[C.rm_diamond_complex_f32](u), C.size_t(len(u)), pointer[C.rm_diamond_complex_f32](v), C.size_t(len(v)), &out, &detail), &detail, "u,u_len,v,v_len,out")
	return float32(out), err
}

// UnitaryDiscriminationFromPhases calls the Rust unitary_discrimination_from_phases function in float64.
func UnitaryDiscriminationFromPhases(prior float64, phases []float64) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_unitary_discrimination_from_phases(C.double(prior), pointer[C.double](phases), C.size_t(len(phases)), &out, &detail), &detail, "prior,phases,phases_len,out")
	return float64(out), err
}

// UnitaryDiscriminationFromPhasesF32 calls the Rust unitary_discrimination_from_phases function in float32.
func UnitaryDiscriminationFromPhasesF32(prior float32, phases []float32) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_unitary_discrimination_from_phases_f32(C.float(prior), pointer[C.float](phases), C.size_t(len(phases)), &out, &detail), &detail, "prior,phases,phases_len,out")
	return float32(out), err
}

// UnitaryDiscriminationQubit calls the Rust unitary_discrimination_qubit function in float64.
func UnitaryDiscriminationQubit(prior float64, u []diamond.Complex[float64], v []diamond.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_unitary_discrimination_qubit(C.double(prior), pointer[C.rm_diamond_complex](u), C.size_t(len(u)), pointer[C.rm_diamond_complex](v), C.size_t(len(v)), &out, &detail), &detail, "prior,u,u_len,v,v_len,out")
	return float64(out), err
}

// UnitaryDiscriminationQubitF32 calls the Rust unitary_discrimination_qubit function in float32.
func UnitaryDiscriminationQubitF32(prior float32, u []diamond.Complex[float32], v []diamond.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_unitary_discrimination_qubit_f32(C.float(prior), pointer[C.rm_diamond_complex_f32](u), C.size_t(len(u)), pointer[C.rm_diamond_complex_f32](v), C.size_t(len(v)), &out, &detail), &detail, "prior,u,u_len,v,v_len,out")
	return float32(out), err
}

// HermitianEigenvalues calls the Rust hermitian_eigenvalues function in float64.
func HermitianEigenvalues(d int, a []diamond.Complex[float64], values []float64) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_hermitian_eigenvalues(C.size_t(d), pointer[C.rm_diamond_complex](a), C.size_t(len(a)), pointer[C.double](values), C.size_t(len(values)), &detail), &detail, "d,a,a_len,values,values_len")
}

// HermitianEigenvaluesF32 calls the Rust hermitian_eigenvalues function in float32.
func HermitianEigenvaluesF32(d int, a []diamond.Complex[float32], values []float32) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_hermitian_eigenvalues_f32(C.size_t(d), pointer[C.rm_diamond_complex_f32](a), C.size_t(len(a)), pointer[C.float](values), C.size_t(len(values)), &detail), &detail, "d,a,a_len,values,values_len")
}

// HermitianEigen calls the Rust hermitian_eigen function in float64.
func HermitianEigen(d int, a []diamond.Complex[float64], values []float64, vectors []diamond.Complex[float64]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_hermitian_eigen(C.size_t(d), pointer[C.rm_diamond_complex](a), C.size_t(len(a)), pointer[C.double](values), C.size_t(len(values)), pointer[C.rm_diamond_complex](vectors), C.size_t(len(vectors)), &detail), &detail, "d,a,a_len,values,values_len,vectors,vectors_len")
}

// HermitianEigenF32 calls the Rust hermitian_eigen function in float32.
func HermitianEigenF32(d int, a []diamond.Complex[float32], values []float32, vectors []diamond.Complex[float32]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_hermitian_eigen_f32(C.size_t(d), pointer[C.rm_diamond_complex_f32](a), C.size_t(len(a)), pointer[C.float](values), C.size_t(len(values)), pointer[C.rm_diamond_complex_f32](vectors), C.size_t(len(vectors)), &detail), &detail, "d,a,a_len,values,values_len,vectors,vectors_len")
}

// PsdSqrt calls the Rust psd_sqrt function in float64.
func PsdSqrt(d int, a []diamond.Complex[float64], out []diamond.Complex[float64]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_psd_sqrt(C.size_t(d), pointer[C.rm_diamond_complex](a), C.size_t(len(a)), pointer[C.rm_diamond_complex](out), C.size_t(len(out)), &detail), &detail, "d,a,a_len,out,out_len")
}

// PsdSqrtF32 calls the Rust psd_sqrt function in float32.
func PsdSqrtF32(d int, a []diamond.Complex[float32], out []diamond.Complex[float32]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_psd_sqrt_f32(C.size_t(d), pointer[C.rm_diamond_complex_f32](a), C.size_t(len(a)), pointer[C.rm_diamond_complex_f32](out), C.size_t(len(out)), &detail), &detail, "d,a,a_len,out,out_len")
}

// TraceNorm calls the Rust trace_norm function in float64.
func TraceNorm(d int, a []diamond.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_trace_norm(C.size_t(d), pointer[C.rm_diamond_complex](a), C.size_t(len(a)), &out, &detail), &detail, "d,a,a_len,out")
	return float64(out), err
}

// TraceNormF32 calls the Rust trace_norm function in float32.
func TraceNormF32(d int, a []diamond.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_trace_norm_f32(C.size_t(d), pointer[C.rm_diamond_complex_f32](a), C.size_t(len(a)), &out, &detail), &detail, "d,a,a_len,out")
	return float32(out), err
}

// OperatorNorm calls the Rust operator_norm function in float64.
func OperatorNorm(d int, a []diamond.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_operator_norm(C.size_t(d), pointer[C.rm_diamond_complex](a), C.size_t(len(a)), &out, &detail), &detail, "d,a,a_len,out")
	return float64(out), err
}

// OperatorNormF32 calls the Rust operator_norm function in float32.
func OperatorNormF32(d int, a []diamond.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_operator_norm_f32(C.size_t(d), pointer[C.rm_diamond_complex_f32](a), C.size_t(len(a)), &out, &detail), &detail, "d,a,a_len,out")
	return float32(out), err
}

// HelstromSuccess calls the Rust helstrom_success function in float64.
func HelstromSuccess(d int, prior float64, rho []diamond.Complex[float64], sigma []diamond.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_helstrom_success(C.size_t(d), C.double(prior), pointer[C.rm_diamond_complex](rho), C.size_t(len(rho)), pointer[C.rm_diamond_complex](sigma), C.size_t(len(sigma)), &out, &detail), &detail, "d,prior,rho,rho_len,sigma,sigma_len,out")
	return float64(out), err
}

// HelstromSuccessF32 calls the Rust helstrom_success function in float32.
func HelstromSuccessF32(d int, prior float32, rho []diamond.Complex[float32], sigma []diamond.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_helstrom_success_f32(C.size_t(d), C.float(prior), pointer[C.rm_diamond_complex_f32](rho), C.size_t(len(rho)), pointer[C.rm_diamond_complex_f32](sigma), C.size_t(len(sigma)), &out, &detail), &detail, "d,prior,rho,rho_len,sigma,sigma_len,out")
	return float32(out), err
}

// ChoiFromKraus calls the Rust choi_from_kraus function in float64.
func ChoiFromKraus(dIn int, dOut int, kraus []diamond.Complex[float64], out []diamond.Complex[float64]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_choi_from_kraus(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex](kraus), C.size_t(len(kraus)), pointer[C.rm_diamond_complex](out), C.size_t(len(out)), &detail), &detail, "d_in,d_out,kraus,kraus_len,out,out_len")
}

// ChoiFromKrausF32 calls the Rust choi_from_kraus function in float32.
func ChoiFromKrausF32(dIn int, dOut int, kraus []diamond.Complex[float32], out []diamond.Complex[float32]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_choi_from_kraus_f32(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex_f32](kraus), C.size_t(len(kraus)), pointer[C.rm_diamond_complex_f32](out), C.size_t(len(out)), &detail), &detail, "d_in,d_out,kraus,kraus_len,out,out_len")
}

// ChoiOfUnitary calls the Rust choi_of_unitary function in float64.
func ChoiOfUnitary(d int, u []diamond.Complex[float64], out []diamond.Complex[float64]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_choi_of_unitary(C.size_t(d), pointer[C.rm_diamond_complex](u), C.size_t(len(u)), pointer[C.rm_diamond_complex](out), C.size_t(len(out)), &detail), &detail, "d,u,u_len,out,out_len")
}

// ChoiOfUnitaryF32 calls the Rust choi_of_unitary function in float32.
func ChoiOfUnitaryF32(d int, u []diamond.Complex[float32], out []diamond.Complex[float32]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_choi_of_unitary_f32(C.size_t(d), pointer[C.rm_diamond_complex_f32](u), C.size_t(len(u)), pointer[C.rm_diamond_complex_f32](out), C.size_t(len(out)), &detail), &detail, "d,u,u_len,out,out_len")
}

// ChoiOutputTrace calls the Rust choi_output_trace function in float64.
func ChoiOutputTrace(dIn int, dOut int, j []diamond.Complex[float64], out []diamond.Complex[float64]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_choi_output_trace(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex](j), C.size_t(len(j)), pointer[C.rm_diamond_complex](out), C.size_t(len(out)), &detail), &detail, "d_in,d_out,j,j_len,out,out_len")
}

// ChoiOutputTraceF32 calls the Rust choi_output_trace function in float32.
func ChoiOutputTraceF32(dIn int, dOut int, j []diamond.Complex[float32], out []diamond.Complex[float32]) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_choi_output_trace_f32(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex_f32](j), C.size_t(len(j)), pointer[C.rm_diamond_complex_f32](out), C.size_t(len(out)), &detail), &detail, "d_in,d_out,j,j_len,out,out_len")
}

// NewDiamondBounds calls the Rust diamond_bounds function in float64.
func NewDiamondBounds(dIn int, dOut int, j []diamond.Complex[float64]) (diamond.Bounds[float64], error) {
	var out C.rm_diamond_bounds
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_diamond_bounds(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex](j), C.size_t(len(j)), &out, &detail), &detail, "d_in,d_out,j,j_len,out")
	return diamond.Bounds[float64]{Lower: float64(out.lower), Upper: float64(out.upper)}, err
}

// NewDiamondBoundsF32 calls the Rust diamond_bounds function in float32.
func NewDiamondBoundsF32(dIn int, dOut int, j []diamond.Complex[float32]) (diamond.Bounds[float32], error) {
	var out C.rm_diamond_bounds_f32
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_diamond_bounds_f32(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex_f32](j), C.size_t(len(j)), &out, &detail), &detail, "d_in,d_out,j,j_len,out")
	return diamond.Bounds[float32]{Lower: float32(out.lower), Upper: float32(out.upper)}, err
}

// DistanceBounds calls the Rust diamond_distance_bounds function in float64.
func DistanceBounds(dIn int, dOut int, j1 []diamond.Complex[float64], j2 []diamond.Complex[float64]) (diamond.Bounds[float64], error) {
	var out C.rm_diamond_bounds
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_diamond_distance_bounds(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex](j1), C.size_t(len(j1)), pointer[C.rm_diamond_complex](j2), C.size_t(len(j2)), &out, &detail), &detail, "d_in,d_out,j1,j1_len,j2,j2_len,out")
	return diamond.Bounds[float64]{Lower: float64(out.lower), Upper: float64(out.upper)}, err
}

// DistanceBoundsF32 calls the Rust diamond_distance_bounds function in float32.
func DistanceBoundsF32(dIn int, dOut int, j1 []diamond.Complex[float32], j2 []diamond.Complex[float32]) (diamond.Bounds[float32], error) {
	var out C.rm_diamond_bounds_f32
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_diamond_distance_bounds_f32(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex_f32](j1), C.size_t(len(j1)), pointer[C.rm_diamond_complex_f32](j2), C.size_t(len(j2)), &out, &detail), &detail, "d_in,d_out,j1,j1_len,j2,j2_len,out")
	return diamond.Bounds[float32]{Lower: float32(out.lower), Upper: float32(out.upper)}, err
}

// LowerAt calls the Rust diamond_lower_at function in float64.
func LowerAt(dIn int, dOut int, j []diamond.Complex[float64], sigma []diamond.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_diamond_lower_at(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex](j), C.size_t(len(j)), pointer[C.rm_diamond_complex](sigma), C.size_t(len(sigma)), &out, &detail), &detail, "d_in,d_out,j,j_len,sigma,sigma_len,out")
	return float64(out), err
}

// LowerAtF32 calls the Rust diamond_lower_at function in float32.
func LowerAtF32(dIn int, dOut int, j []diamond.Complex[float32], sigma []diamond.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_diamond_lower_at_f32(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex_f32](j), C.size_t(len(j)), pointer[C.rm_diamond_complex_f32](sigma), C.size_t(len(sigma)), &out, &detail), &detail, "d_in,d_out,j,j_len,sigma,sigma_len,out")
	return float32(out), err
}

// LowerProduct calls the Rust diamond_lower_product function in float64.
func LowerProduct(dIn int, dOut int, j []diamond.Complex[float64], ket []diamond.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_diamond_lower_product(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex](j), C.size_t(len(j)), pointer[C.rm_diamond_complex](ket), C.size_t(len(ket)), &out, &detail), &detail, "d_in,d_out,j,j_len,ket,ket_len,out")
	return float64(out), err
}

// LowerProductF32 calls the Rust diamond_lower_product function in float32.
func LowerProductF32(dIn int, dOut int, j []diamond.Complex[float32], ket []diamond.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_diamond_lower_product_f32(C.size_t(dIn), C.size_t(dOut), pointer[C.rm_diamond_complex_f32](j), C.size_t(len(j)), pointer[C.rm_diamond_complex_f32](ket), C.size_t(len(ket)), &out, &detail), &detail, "d_in,d_out,j,j_len,ket,ket_len,out")
	return float32(out), err
}

// PauliTwirl calls the Rust pauli_twirl function in float64.
func PauliTwirl(n int, j []diamond.Complex[float64], out []float64) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_pauli_twirl(C.size_t(n), pointer[C.rm_diamond_complex](j), C.size_t(len(j)), pointer[C.double](out), C.size_t(len(out)), &detail), &detail, "n,j,j_len,out,out_len")
}

// PauliTwirlF32 calls the Rust pauli_twirl function in float32.
func PauliTwirlF32(n int, j []diamond.Complex[float32], out []float32) error {
	var detail C.rm_diamond_error_detail
	return status(C.rm_diamond_pauli_twirl_f32(C.size_t(n), pointer[C.rm_diamond_complex_f32](j), C.size_t(len(j)), pointer[C.float](out), C.size_t(len(out)), &detail), &detail, "n,j,j_len,out,out_len")
}

// AverageGateFidelity calls the Rust average_gate_fidelity function in float64.
func AverageGateFidelity(d int, j []diamond.Complex[float64]) (float64, error) {
	var out C.double
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_average_gate_fidelity(C.size_t(d), pointer[C.rm_diamond_complex](j), C.size_t(len(j)), &out, &detail), &detail, "d,j,j_len,out")
	return float64(out), err
}

// AverageGateFidelityF32 calls the Rust average_gate_fidelity function in float32.
func AverageGateFidelityF32(d int, j []diamond.Complex[float32]) (float32, error) {
	var out C.float
	var detail C.rm_diamond_error_detail
	err := status(C.rm_diamond_average_gate_fidelity_f32(C.size_t(d), pointer[C.rm_diamond_complex_f32](j), C.size_t(len(j)), &out, &detail), &detail, "d,j,j_len,out")
	return float32(out), err
}
