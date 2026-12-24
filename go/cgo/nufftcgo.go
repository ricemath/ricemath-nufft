//go:build cgo

package nufftcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_nufft_capi.a -ldl -lpthread -lm

#include <stddef.h>
#include <stdint.h>
#include "ricemath_nufft.h"

// The shims below choose the float64 or the float32 C function (f), the type
// (t) and the number of axes (dim), so that each Go helper makes one cgo call.
// A pointer is void*: the C function takes the type of its own form.
#define F(fn, ...) (f ? fn##_f32(__VA_ARGS__) : fn(__VA_ARGS__))
#define G2(pre, post, ...) \
	(dim == 2 ? F(pre##_2d##post, __VA_ARGS__) : F(pre##_3d##post, __VA_ARGS__))
#define G3(pre, post, ...) \
	(dim == 1 ? F(pre##_1d##post, __VA_ARGS__) : G2(pre, post, __VA_ARGS__))
#define CV const void *
#define MV void *
#define ER rm_nufft_error *e

static int32_t s_direct(int f, int t, CV p, size_t np, CV s, size_t ns, int sign, MV o, size_t no, ER)
{
	return t == 1 ? F(rm_nufft_nudft1_direct, p, np, s, ns, sign, o, no, e)
	              : F(rm_nufft_nudft2_direct, p, np, s, ns, sign, o, no, e);
}

static int32_t s_direct_u(int f, CV p, size_t np, CV s, size_t ns, CV ss, size_t nss, CV sp, size_t nsp,
	int sign, MV o, size_t no, MV v, size_t nv, ER)
{
	return F(rm_nufft_nudft1_direct_u, p, np, s, ns, ss, nss, sp, nsp, sign, o, no, v, nv, e);
}

static int32_t s_scratch_len(int f, size_t n, double eps, size_t *len, ER)
{
	return F(rm_nufft_scratch_len, n, eps, len, e);
}

static int32_t s_nufft(int f, int t, CV p, size_t np, CV s, size_t ns, int sign, double eps, MV o, size_t no,
	MV sc, size_t nsc, ER)
{
	return t == 1 ? F(rm_nufft_nufft1, p, np, s, ns, sign, eps, o, no, sc, nsc, e)
	              : F(rm_nufft_nufft2, p, np, s, ns, sign, eps, o, no, sc, nsc, e);
}

static int32_t s_nufft_u(int f, int t, CV p, size_t np, CV s, size_t ns, CV ss, size_t nss, CV sp, size_t nsp,
	int sign, double eps, MV o, size_t no, MV v, size_t nv, MV sc, size_t nsc, ER)
{
	return t == 1 ? F(rm_nufft_nufft1_u, p, np, s, ns, ss, nss, sp, nsp, sign, eps, o, no, v, nv, sc, nsc, e)
	              : F(rm_nufft_nufft2_u, p, np, s, ns, ss, nss, sp, nsp, sign, eps, o, no, v, nv, sc, nsc, e);
}

static int32_t s_polar(int f, double re, double im, double vr, double vi, double cov, double *o, ER)
{
	int32_t st;
	if (f) {
		rm_nufft_complex_f32 v = {(float)re, (float)im};
		rm_nufft_complex_variance_f32 w = {(float)vr, (float)vi, (float)cov};
		rm_nufft_polar_value_f32 r;
		st = rm_nufft_polar_f32(v, w, &r, e);
		if (st == RM_NUFFT_OK) {
			o[0] = r.amplitude; o[1] = r.amplitude_std_dev; o[2] = r.phase; o[3] = r.phase_std_dev;
		}
	} else {
		rm_nufft_complex v = {re, im};
		rm_nufft_complex_variance w = {vr, vi, cov};
		rm_nufft_polar_value r;
		st = rm_nufft_polar(v, w, &r, e);
		if (st == RM_NUFFT_OK) {
			o[0] = r.amplitude; o[1] = r.amplitude_std_dev; o[2] = r.phase; o[3] = r.phase_std_dev;
		}
	}
	return st;
}

static int32_t s_grid_len(int f, int dim, CV shape, double eps, size_t *len, ER)
{
	return dim == 2 ? F(rm_nufft_grid_scratch_len_2d, shape, eps, len, e)
	                : F(rm_nufft_grid_scratch_len_3d, shape, eps, len, e);
}

static int32_t s_grid(int f, int dim, int t, CV p, size_t np, CV s, size_t ns, CV shape, int sign, double eps,
	MV o, size_t no, MV sc, size_t nsc, ER)
{
	return t == 1 ? G2(rm_nufft_nufft1, , p, np, s, ns, shape, sign, eps, o, no, sc, nsc, e)
	              : G2(rm_nufft_nufft2, , p, np, s, ns, shape, sign, eps, o, no, sc, nsc, e);
}

static int32_t s_grid_u(int f, int dim, int t, CV p, size_t np, CV s, size_t ns, CV ss, size_t nss, CV sp,
	size_t nsp, CV shape, int sign, double eps, MV o, size_t no, MV v, size_t nv, MV sc, size_t nsc, ER)
{
	return t == 1
		? G2(rm_nufft_nufft1, _u, p, np, s, ns, ss, nss, sp, nsp, shape, sign, eps, o, no, v, nv, sc, nsc, e)
		: G2(rm_nufft_nufft2, _u, p, np, s, ns, ss, nss, sp, nsp, shape, sign, eps, o, no, v, nv, sc, nsc, e);
}

static int32_t s_t3_len(int f, int dim, CV p, size_t np, CV tg, size_t nt, double eps, size_t *len, ER)
{
	return G3(rm_nufft_nufft3_scratch_len, , p, np, tg, nt, eps, len, e);
}

static int32_t s_t3(int f, int dim, CV p, size_t np, CV s, size_t ns, CV tg, size_t nt, int sign, double eps,
	MV o, size_t no, MV sc, size_t nsc, ER)
{
	return G3(rm_nufft_nufft3, , p, np, s, ns, tg, nt, sign, eps, o, no, sc, nsc, e);
}

static int32_t s_t3_u(int f, int dim, CV p, size_t np, CV s, size_t ns, CV ss, size_t nss, CV sp, size_t nsp,
	CV tg, size_t nt, int sign, double eps, MV o, size_t no, MV v, size_t nv, MV sc, size_t nsc, ER)
{
	return G3(rm_nufft_nufft3, _u, p, np, s, ns, ss, nss, sp, nsp, tg, nt, sign, eps, o, no, v, nv, sc, nsc, e);
}

static int32_t s_batch(int f, int t, CV p, size_t np, CV s, size_t ns, size_t count, int sign, double eps,
	int mo, MV o, size_t no, MV ord, size_t nord, MV sc, size_t nsc, ER)
{
	return t == 1 ? F(rm_nufft_nufft1_batch, p, np, s, ns, count, sign, eps, mo, o, no, ord, nord, sc, nsc, e)
	              : F(rm_nufft_nufft2_batch, p, np, s, ns, count, sign, eps, mo, o, no, ord, nord, sc, nsc, e);
}

static int32_t s_batch_u(int f, int t, CV p, size_t np, CV s, size_t ns, CV ss, size_t nss, CV sp, size_t nsp,
	size_t count, int sign, double eps, int mo, MV o, size_t no, MV v, size_t nv, MV ord, size_t nord, MV sc,
	size_t nsc, ER)
{
	return t == 1
		? F(rm_nufft_nufft1_batch_u, p, np, s, ns, ss, nss, sp, nsp, count, sign, eps, mo, o, no, v, nv, ord, nord,
			sc, nsc, e)
		: F(rm_nufft_nufft2_batch_u, p, np, s, ns, ss, nss, sp, nsp, count, sign, eps, mo, o, no, v, nv, ord, nord,
			sc, nsc, e);
}
*/
import "C"

import (
	"fmt"
	"unsafe"

	nufft "github.com/ricemath/ricemath-nufft/go"
)

// cx is the complex number of package nufft.
type cx[T nufft.Float] = nufft.Complex[T]

// cvar is the variance of a complex number of package nufft.
type cvar[T nufft.Float] = nufft.ComplexVariance[T]

// flag is 1 for the float32 C functions and 0 for the float64 ones.
func flag[T nufft.Float]() C.int {
	if unsafe.Sizeof(T(0)) == 4 {
		return 1
	}
	return 0
}

// ptr is the address of the first item of a slice, or nil for an empty slice
// (the C library takes a null pointer with length 0 as an empty slice). The
// slices have items without pointers, so the cgo rules hold.
func ptr[S any](s []S) unsafe.Pointer {
	if len(s) == 0 {
		return nil
	}
	return unsafe.Pointer(&s[0]) //nolint:gosec // the address of a slice for the C boundary
}

// sz is a length as a C size.
func sz(n int) C.size_t {
	return C.size_t(n) //nolint:gosec // a length is not negative
}

// check gives the error of package nufft for a status of the C library.
func check(status C.int32_t, e *C.rm_nufft_error) error {
	if status == C.RM_NUFFT_OK {
		return nil
	}
	name, reason := C.GoString(&e.name[0]), C.GoString(&e.reason[0])
	switch status {
	case C.RM_NUFFT_INVALID_INPUT:
		return &nufft.InvalidInputError{Name: name, Reason: reason}
	case C.RM_NUFFT_LENGTH:
		return &nufft.LengthError{Name: name, Expected: int(e.expected), Found: int(e.found)} //nolint:gosec // a length
	case C.RM_NUFFT_OVERFLOW:
		return &nufft.OverflowError{Function: name}
	case C.RM_NUFFT_NULL_POINTER:
		return fmt.Errorf("nufftcgo: status RM_NUFFT_NULL_POINTER: %s: %s", name, reason)
	case C.RM_NUFFT_INTERNAL:
		return fmt.Errorf("nufftcgo: status RM_NUFFT_INTERNAL: %s: %s", name, reason)
	}
	return fmt.Errorf("nufftcgo: unknown status %d: %s: %s", int(status), name, reason)
}

// rowsOf flattens rows of dim values. A row of another width is an error that
// names the input.
func rowsOf[T nufft.Float](rows [][]T, dim int, name string) ([]T, error) {
	flat := make([]T, 0, len(rows)*dim)
	for _, r := range rows {
		if len(r) != dim {
			return nil, &nufft.LengthError{Name: name, Expected: dim, Found: len(r)}
		}
		flat = append(flat, r...)
	}
	return flat, nil
}

// flat2 and flat3 give the flat points of rows of two or three axes.
func flat2[T nufft.Float](rows [][2]T) []T {
	flat := make([]T, 0, 2*len(rows))
	for _, r := range rows {
		flat = append(flat, r[:]...)
	}
	return flat
}

func flat3[T nufft.Float](rows [][3]T) []T {
	flat := make([]T, 0, 3*len(rows))
	for _, r := range rows {
		flat = append(flat, r[:]...)
	}
	return flat
}

// dimension gives the number of axes of the rows of points and targets, like
// the pure Go package: 1, 2 or 3, the same in all rows; 1 for no row.
func dimension[T nufft.Float](points, targets [][]T) (int, error) {
	dim := 0
	for _, set := range []struct {
		name string
		rows [][]T
	}{{"points", points}, {"targets", targets}} {
		for _, r := range set.rows {
			if dim == 0 {
				dim = len(r)
			}
			if len(r) != dim || dim < 1 || dim > 3 {
				return 0, &nufft.InvalidInputError{Name: set.name, Reason: "dimension must be 1, 2 or 3"}
			}
		}
	}
	return max(dim, 1), nil
}

// shapeOf gives the shape as C sizes, and its number of axes.
func shapeOf(shape []int) ([]C.size_t, error) {
	if len(shape) < 2 || len(shape) > 3 {
		return nil, &nufft.InvalidInputError{Name: "shape", Reason: "needs two or three nonzero axes"}
	}
	out := make([]C.size_t, len(shape))
	for i, v := range shape {
		out[i] = sz(v)
	}
	return out, nil
}

func scratchLen[T nufft.Float](n int, eps T) (int, error) {
	var e C.rm_nufft_error
	var length C.size_t
	st := C.s_scratch_len(flag[T](), sz(n), C.double(eps), &length, &e)
	return int(length), check(st, &e) //nolint:gosec // a length of the library
}

func direct[T nufft.Float](t int, points []T, values []cx[T], sign nufft.Sign, out []cx[T]) error {
	var e C.rm_nufft_error
	st := C.s_direct(flag[T](), C.int(t), ptr(points), sz(len(points)), ptr(values), sz(len(values)),
		C.int(sign), ptr(out), sz(len(out)), &e)
	return check(st, &e)
}

func directU[T nufft.Float](
	points []T, values []cx[T], sd nufft.InputStdDev[T], sign nufft.Sign, out []cx[T], variance []cvar[T],
) error {
	var e C.rm_nufft_error
	st := C.s_direct_u(flag[T](), ptr(points), sz(len(points)), ptr(values), sz(len(values)),
		ptr(sd.Strengths), sz(len(sd.Strengths)), ptr(sd.Points), sz(len(sd.Points)),
		C.int(sign), ptr(out), sz(len(out)), ptr(variance), sz(len(variance)), &e)
	return check(st, &e)
}

func transform[T nufft.Float](
	t int, points []T, values []cx[T], sign nufft.Sign, eps T, out, scratch []cx[T],
) error {
	var e C.rm_nufft_error
	st := C.s_nufft(flag[T](), C.int(t), ptr(points), sz(len(points)), ptr(values), sz(len(values)),
		C.int(sign), C.double(eps), ptr(out), sz(len(out)), ptr(scratch), sz(len(scratch)), &e)
	return check(st, &e)
}

func transformU[T nufft.Float](
	t int, points []T, values []cx[T], sd nufft.InputStdDev[T], sign nufft.Sign, eps T,
	out []cx[T], variance []cvar[T], scratch []cx[T],
) error {
	var e C.rm_nufft_error
	st := C.s_nufft_u(flag[T](), C.int(t), ptr(points), sz(len(points)), ptr(values), sz(len(values)),
		ptr(sd.Strengths), sz(len(sd.Strengths)), ptr(sd.Points), sz(len(sd.Points)),
		C.int(sign), C.double(eps), ptr(out), sz(len(out)), ptr(variance), sz(len(variance)),
		ptr(scratch), sz(len(scratch)), &e)
	return check(st, &e)
}

func newPolar[T nufft.Float](value cx[T], variance cvar[T]) (nufft.Polar[T], error) {
	var e C.rm_nufft_error
	var o [4]C.double
	st := C.s_polar(flag[T](), C.double(value.Re), C.double(value.Im), C.double(variance.Re),
		C.double(variance.Im), C.double(variance.Covariance), &o[0], &e)
	if err := check(st, &e); err != nil {
		return nufft.Polar[T]{}, err
	}
	return nufft.Polar[T]{Amplitude: T(o[0]), AmplitudeStdDev: T(o[1]), Phase: T(o[2]), PhaseStdDev: T(o[3])}, nil
}

func gridScratchLen[T nufft.Float](shape []int, eps T) (int, error) {
	s, err := shapeOf(shape)
	if err != nil {
		return 0, err
	}
	var e C.rm_nufft_error
	var length C.size_t
	st := C.s_grid_len(flag[T](), C.int(len(s)), ptr(s), C.double(eps), &length, &e)
	return int(length), check(st, &e) //nolint:gosec // a length of the library
}

func grid[T nufft.Float](
	t int, coords []T, values []cx[T], shape []int, sign nufft.Sign, eps T, out, scratch []cx[T],
) error {
	s, err := shapeOf(shape)
	if err != nil {
		return err
	}
	var e C.rm_nufft_error
	st := C.s_grid(flag[T](), C.int(len(s)), C.int(t), ptr(coords), sz(len(coords)/len(s)),
		ptr(values), sz(len(values)), ptr(s), C.int(sign), C.double(eps), ptr(out), sz(len(out)),
		ptr(scratch), sz(len(scratch)), &e)
	return check(st, &e)
}

func gridU[T nufft.Float](
	t int, coords []T, values []cx[T], shape []int, sd nufft.GridStdDev[T], sign nufft.Sign, eps T,
	out []cx[T], variance []cvar[T], scratch []cx[T],
) error {
	s, err := shapeOf(shape)
	if err != nil {
		return err
	}
	sp, err := rowsOf(sd.Points, len(s), "std_dev")
	if err != nil {
		return err
	}
	var e C.rm_nufft_error
	st := C.s_grid_u(flag[T](), C.int(len(s)), C.int(t), ptr(coords), sz(len(coords)/len(s)),
		ptr(values), sz(len(values)), ptr(sd.Strengths), sz(len(sd.Strengths)), ptr(sp), sz(len(sd.Points)),
		ptr(s), C.int(sign), C.double(eps), ptr(out), sz(len(out)), ptr(variance), sz(len(variance)),
		ptr(scratch), sz(len(scratch)), &e)
	return check(st, &e)
}

func nufft3ScratchLen[T nufft.Float](points, targets [][]T, eps T) (int, error) {
	dim, err := dimension(points, targets)
	if err != nil {
		return 0, err
	}
	p, _ := rowsOf(points, dim, "points")
	tg, _ := rowsOf(targets, dim, "targets")
	var e C.rm_nufft_error
	var length C.size_t
	st := C.s_t3_len(flag[T](), C.int(dim), ptr(p), sz(len(points)), ptr(tg), sz(len(targets)),
		C.double(eps), &length, &e)
	return int(length), check(st, &e) //nolint:gosec // a length of the library
}

func nufft3[T nufft.Float](
	points [][]T, values []cx[T], targets [][]T, sign nufft.Sign, eps T, out, scratch []cx[T],
) error {
	dim, err := dimension(points, targets)
	if err != nil {
		return err
	}
	p, _ := rowsOf(points, dim, "points")
	tg, _ := rowsOf(targets, dim, "targets")
	var e C.rm_nufft_error
	st := C.s_t3(flag[T](), C.int(dim), ptr(p), sz(len(points)), ptr(values), sz(len(values)),
		ptr(tg), sz(len(targets)), C.int(sign), C.double(eps), ptr(out), sz(len(out)),
		ptr(scratch), sz(len(scratch)), &e)
	return check(st, &e)
}

func nufft3U[T nufft.Float](
	points [][]T, values []cx[T], targets [][]T, sd nufft.GridStdDev[T], sign nufft.Sign, eps T,
	out []cx[T], variance []cvar[T], scratch []cx[T],
) error {
	dim, err := dimension(points, targets)
	if err != nil {
		return err
	}
	p, _ := rowsOf(points, dim, "points")
	tg, _ := rowsOf(targets, dim, "targets")
	sp, err := rowsOf(sd.Points, dim, "std_dev")
	if err != nil {
		return err
	}
	var e C.rm_nufft_error
	st := C.s_t3_u(flag[T](), C.int(dim), ptr(p), sz(len(points)), ptr(values), sz(len(values)),
		ptr(sd.Strengths), sz(len(sd.Strengths)), ptr(sp), sz(len(sd.Points)),
		ptr(tg), sz(len(targets)), C.int(sign), C.double(eps), ptr(out), sz(len(out)),
		ptr(variance), sz(len(variance)), ptr(scratch), sz(len(scratch)), &e)
	return check(st, &e)
}

func batch[T nufft.Float](
	t int, points []T, values []cx[T], setup nufft.BatchSetup[T], out []cx[T], memory nufft.Memory[T],
) error {
	var e C.rm_nufft_error
	st := C.s_batch(flag[T](), C.int(t), ptr(points), sz(len(points)), ptr(values), sz(len(values)),
		sz(setup.Count), C.int(setup.Sign), C.double(setup.Eps), C.int(setup.ModeOrder),
		ptr(out), sz(len(out)), ptr(memory.Order), sz(len(memory.Order)),
		ptr(memory.Scratch), sz(len(memory.Scratch)), &e)
	return check(st, &e)
}

func batchU[T nufft.Float](
	t int, points []T, values []cx[T], sd nufft.InputStdDev[T], setup nufft.BatchSetup[T],
	out []cx[T], variance []cvar[T], memory nufft.Memory[T],
) error {
	var e C.rm_nufft_error
	st := C.s_batch_u(flag[T](), C.int(t), ptr(points), sz(len(points)), ptr(values), sz(len(values)),
		ptr(sd.Strengths), sz(len(sd.Strengths)), ptr(sd.Points), sz(len(sd.Points)),
		sz(setup.Count), C.int(setup.Sign), C.double(setup.Eps), C.int(setup.ModeOrder),
		ptr(out), sz(len(out)), ptr(variance), sz(len(variance)),
		ptr(memory.Order), sz(len(memory.Order)), ptr(memory.Scratch), sz(len(memory.Scratch)), &e)
	return check(st, &e)
}

// ScratchLen is the float64 form of nufft.ScratchLen, over the C function of the Rust
// function nufft_scratch_len. It has the errors of nufft.ScratchLen.
func ScratchLen(n int, eps float64) (int, error) {
	return scratchLen(n, eps)
}

// ScratchLenF32 is the float32 form of nufft.ScratchLen, over the C function of the Rust
// function nufft_scratch_len. It has the errors of nufft.ScratchLen.
func ScratchLenF32(n int, eps float32) (int, error) {
	return scratchLen(n, eps)
}

// Nudft1Direct is the float64 form of nufft.Nudft1Direct, over the C function of the Rust
// function nudft1_direct. It has the errors of nufft.Nudft1Direct.
func Nudft1Direct(points []float64, strengths []nufft.Complex[float64], sign nufft.Sign, out []nufft.Complex[float64]) error {
	return direct(1, points, strengths, sign, out)
}

// Nudft1DirectF32 is the float32 form of nufft.Nudft1Direct, over the C function of the Rust
// function nudft1_direct. It has the errors of nufft.Nudft1Direct.
func Nudft1DirectF32(points []float32, strengths []nufft.Complex[float32], sign nufft.Sign, out []nufft.Complex[float32]) error {
	return direct(1, points, strengths, sign, out)
}

// Nudft2Direct is the float64 form of nufft.Nudft2Direct, over the C function of the Rust
// function nudft2_direct. It has the errors of nufft.Nudft2Direct.
func Nudft2Direct(points []float64, modes []nufft.Complex[float64], sign nufft.Sign, out []nufft.Complex[float64]) error {
	return direct(2, points, modes, sign, out)
}

// Nudft2DirectF32 is the float32 form of nufft.Nudft2Direct, over the C function of the Rust
// function nudft2_direct. It has the errors of nufft.Nudft2Direct.
func Nudft2DirectF32(points []float32, modes []nufft.Complex[float32], sign nufft.Sign, out []nufft.Complex[float32]) error {
	return direct(2, points, modes, sign, out)
}

// Nudft1DirectU is the float64 form of nufft.Nudft1DirectU, over the C function of the Rust
// function nudft1_direct_u. It has the errors of nufft.Nudft1DirectU.
func Nudft1DirectU(points []float64, strengths []nufft.Complex[float64], stdDev nufft.InputStdDev[float64], sign nufft.Sign, out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64]) error {
	return directU(points, strengths, stdDev, sign, out, variance)
}

// Nudft1DirectUF32 is the float32 form of nufft.Nudft1DirectU, over the C function of the Rust
// function nudft1_direct_u. It has the errors of nufft.Nudft1DirectU.
func Nudft1DirectUF32(points []float32, strengths []nufft.Complex[float32], stdDev nufft.InputStdDev[float32], sign nufft.Sign, out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32]) error {
	return directU(points, strengths, stdDev, sign, out, variance)
}

// Nufft1 is the float64 form of nufft.Nufft1, over the C function of the Rust
// function nufft1. It has the errors of nufft.Nufft1.
func Nufft1(points []float64, strengths []nufft.Complex[float64], sign nufft.Sign, eps float64, out, scratch []nufft.Complex[float64]) error {
	return transform(1, points, strengths, sign, eps, out, scratch)
}

// Nufft1F32 is the float32 form of nufft.Nufft1, over the C function of the Rust
// function nufft1. It has the errors of nufft.Nufft1.
func Nufft1F32(points []float32, strengths []nufft.Complex[float32], sign nufft.Sign, eps float32, out, scratch []nufft.Complex[float32]) error {
	return transform(1, points, strengths, sign, eps, out, scratch)
}

// Nufft2 is the float64 form of nufft.Nufft2, over the C function of the Rust
// function nufft2. It has the errors of nufft.Nufft2.
func Nufft2(points []float64, modes []nufft.Complex[float64], sign nufft.Sign, eps float64, out, scratch []nufft.Complex[float64]) error {
	return transform(2, points, modes, sign, eps, out, scratch)
}

// Nufft2F32 is the float32 form of nufft.Nufft2, over the C function of the Rust
// function nufft2. It has the errors of nufft.Nufft2.
func Nufft2F32(points []float32, modes []nufft.Complex[float32], sign nufft.Sign, eps float32, out, scratch []nufft.Complex[float32]) error {
	return transform(2, points, modes, sign, eps, out, scratch)
}

// Nufft1U is the float64 form of nufft.Nufft1U, over the C function of the Rust
// function nufft1_u. It has the errors of nufft.Nufft1U.
func Nufft1U(points []float64, strengths []nufft.Complex[float64], stdDev nufft.InputStdDev[float64], sign nufft.Sign, eps float64, out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], scratch []nufft.Complex[float64]) error {
	return transformU(1, points, strengths, stdDev, sign, eps, out, variance, scratch)
}

// Nufft1UF32 is the float32 form of nufft.Nufft1U, over the C function of the Rust
// function nufft1_u. It has the errors of nufft.Nufft1U.
func Nufft1UF32(points []float32, strengths []nufft.Complex[float32], stdDev nufft.InputStdDev[float32], sign nufft.Sign, eps float32, out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], scratch []nufft.Complex[float32]) error {
	return transformU(1, points, strengths, stdDev, sign, eps, out, variance, scratch)
}

// Nufft2U is the float64 form of nufft.Nufft2U, over the C function of the Rust
// function nufft2_u. It has the errors of nufft.Nufft2U.
func Nufft2U(points []float64, modes []nufft.Complex[float64], stdDev nufft.InputStdDev[float64], sign nufft.Sign, eps float64, out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], scratch []nufft.Complex[float64]) error {
	return transformU(2, points, modes, stdDev, sign, eps, out, variance, scratch)
}

// Nufft2UF32 is the float32 form of nufft.Nufft2U, over the C function of the Rust
// function nufft2_u. It has the errors of nufft.Nufft2U.
func Nufft2UF32(points []float32, modes []nufft.Complex[float32], stdDev nufft.InputStdDev[float32], sign nufft.Sign, eps float32, out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], scratch []nufft.Complex[float32]) error {
	return transformU(2, points, modes, stdDev, sign, eps, out, variance, scratch)
}

// NewPolar is the float64 form of nufft.NewPolar, over the C function of the Rust
// function polar. It has the errors of nufft.NewPolar.
func NewPolar(value nufft.Complex[float64], variance nufft.ComplexVariance[float64]) (nufft.Polar[float64], error) {
	return newPolar(value, variance)
}

// NewPolarF32 is the float32 form of nufft.NewPolar, over the C function of the Rust
// function polar. It has the errors of nufft.NewPolar.
func NewPolarF32(value nufft.Complex[float32], variance nufft.ComplexVariance[float32]) (nufft.Polar[float32], error) {
	return newPolar(value, variance)
}

// GridScratchLen is the float64 form of nufft.GridScratchLen, over the C function of the Rust
// function nufft_grid_scratch_len. It has the errors of nufft.GridScratchLen.
func GridScratchLen(shape []int, eps float64) (int, error) {
	return gridScratchLen(shape, eps)
}

// GridScratchLenF32 is the float32 form of nufft.GridScratchLen, over the C function of the Rust
// function nufft_grid_scratch_len. It has the errors of nufft.GridScratchLen.
func GridScratchLenF32(shape []int, eps float32) (int, error) {
	return gridScratchLen(shape, eps)
}

// Nufft12d is the float64 form of nufft.Nufft12d, over the C function of the Rust
// function nufft1_2d. It has the errors of nufft.Nufft12d.
func Nufft12d(points [][2]float64, strengths []nufft.Complex[float64], shape [2]int, sign nufft.Sign, eps float64, out, scratch []nufft.Complex[float64]) error {
	return grid(1, flat2(points), strengths, shape[:], sign, eps, out, scratch)
}

// Nufft12dF32 is the float32 form of nufft.Nufft12d, over the C function of the Rust
// function nufft1_2d. It has the errors of nufft.Nufft12d.
func Nufft12dF32(points [][2]float32, strengths []nufft.Complex[float32], shape [2]int, sign nufft.Sign, eps float32, out, scratch []nufft.Complex[float32]) error {
	return grid(1, flat2(points), strengths, shape[:], sign, eps, out, scratch)
}

// Nufft12dU is the float64 form of nufft.Nufft12dU, over the C function of the Rust
// function nufft1_2d_u. It has the errors of nufft.Nufft12dU.
func Nufft12dU(points [][2]float64, strengths []nufft.Complex[float64], shape [2]int, stdDev nufft.GridStdDev[float64], sign nufft.Sign, eps float64, out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], scratch []nufft.Complex[float64]) error {
	return gridU(1, flat2(points), strengths, shape[:], stdDev, sign, eps, out, variance, scratch)
}

// Nufft12dUF32 is the float32 form of nufft.Nufft12dU, over the C function of the Rust
// function nufft1_2d_u. It has the errors of nufft.Nufft12dU.
func Nufft12dUF32(points [][2]float32, strengths []nufft.Complex[float32], shape [2]int, stdDev nufft.GridStdDev[float32], sign nufft.Sign, eps float32, out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], scratch []nufft.Complex[float32]) error {
	return gridU(1, flat2(points), strengths, shape[:], stdDev, sign, eps, out, variance, scratch)
}

// Nufft22d is the float64 form of nufft.Nufft22d, over the C function of the Rust
// function nufft2_2d. It has the errors of nufft.Nufft22d.
func Nufft22d(points [][2]float64, modes []nufft.Complex[float64], shape [2]int, sign nufft.Sign, eps float64, out, scratch []nufft.Complex[float64]) error {
	return grid(2, flat2(points), modes, shape[:], sign, eps, out, scratch)
}

// Nufft22dF32 is the float32 form of nufft.Nufft22d, over the C function of the Rust
// function nufft2_2d. It has the errors of nufft.Nufft22d.
func Nufft22dF32(points [][2]float32, modes []nufft.Complex[float32], shape [2]int, sign nufft.Sign, eps float32, out, scratch []nufft.Complex[float32]) error {
	return grid(2, flat2(points), modes, shape[:], sign, eps, out, scratch)
}

// Nufft22dU is the float64 form of nufft.Nufft22dU, over the C function of the Rust
// function nufft2_2d_u. It has the errors of nufft.Nufft22dU.
func Nufft22dU(points [][2]float64, modes []nufft.Complex[float64], shape [2]int, stdDev nufft.GridStdDev[float64], sign nufft.Sign, eps float64, out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], scratch []nufft.Complex[float64]) error {
	return gridU(2, flat2(points), modes, shape[:], stdDev, sign, eps, out, variance, scratch)
}

// Nufft22dUF32 is the float32 form of nufft.Nufft22dU, over the C function of the Rust
// function nufft2_2d_u. It has the errors of nufft.Nufft22dU.
func Nufft22dUF32(points [][2]float32, modes []nufft.Complex[float32], shape [2]int, stdDev nufft.GridStdDev[float32], sign nufft.Sign, eps float32, out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], scratch []nufft.Complex[float32]) error {
	return gridU(2, flat2(points), modes, shape[:], stdDev, sign, eps, out, variance, scratch)
}

// Nufft13d is the float64 form of nufft.Nufft13d, over the C function of the Rust
// function nufft1_3d. It has the errors of nufft.Nufft13d.
func Nufft13d(points [][3]float64, strengths []nufft.Complex[float64], shape [3]int, sign nufft.Sign, eps float64, out, scratch []nufft.Complex[float64]) error {
	return grid(1, flat3(points), strengths, shape[:], sign, eps, out, scratch)
}

// Nufft13dF32 is the float32 form of nufft.Nufft13d, over the C function of the Rust
// function nufft1_3d. It has the errors of nufft.Nufft13d.
func Nufft13dF32(points [][3]float32, strengths []nufft.Complex[float32], shape [3]int, sign nufft.Sign, eps float32, out, scratch []nufft.Complex[float32]) error {
	return grid(1, flat3(points), strengths, shape[:], sign, eps, out, scratch)
}

// Nufft13dU is the float64 form of nufft.Nufft13dU, over the C function of the Rust
// function nufft1_3d_u. It has the errors of nufft.Nufft13dU.
func Nufft13dU(points [][3]float64, strengths []nufft.Complex[float64], shape [3]int, stdDev nufft.GridStdDev[float64], sign nufft.Sign, eps float64, out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], scratch []nufft.Complex[float64]) error {
	return gridU(1, flat3(points), strengths, shape[:], stdDev, sign, eps, out, variance, scratch)
}

// Nufft13dUF32 is the float32 form of nufft.Nufft13dU, over the C function of the Rust
// function nufft1_3d_u. It has the errors of nufft.Nufft13dU.
func Nufft13dUF32(points [][3]float32, strengths []nufft.Complex[float32], shape [3]int, stdDev nufft.GridStdDev[float32], sign nufft.Sign, eps float32, out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], scratch []nufft.Complex[float32]) error {
	return gridU(1, flat3(points), strengths, shape[:], stdDev, sign, eps, out, variance, scratch)
}

// Nufft23d is the float64 form of nufft.Nufft23d, over the C function of the Rust
// function nufft2_3d. It has the errors of nufft.Nufft23d.
func Nufft23d(points [][3]float64, modes []nufft.Complex[float64], shape [3]int, sign nufft.Sign, eps float64, out, scratch []nufft.Complex[float64]) error {
	return grid(2, flat3(points), modes, shape[:], sign, eps, out, scratch)
}

// Nufft23dF32 is the float32 form of nufft.Nufft23d, over the C function of the Rust
// function nufft2_3d. It has the errors of nufft.Nufft23d.
func Nufft23dF32(points [][3]float32, modes []nufft.Complex[float32], shape [3]int, sign nufft.Sign, eps float32, out, scratch []nufft.Complex[float32]) error {
	return grid(2, flat3(points), modes, shape[:], sign, eps, out, scratch)
}

// Nufft23dU is the float64 form of nufft.Nufft23dU, over the C function of the Rust
// function nufft2_3d_u. It has the errors of nufft.Nufft23dU.
func Nufft23dU(points [][3]float64, modes []nufft.Complex[float64], shape [3]int, stdDev nufft.GridStdDev[float64], sign nufft.Sign, eps float64, out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], scratch []nufft.Complex[float64]) error {
	return gridU(2, flat3(points), modes, shape[:], stdDev, sign, eps, out, variance, scratch)
}

// Nufft23dUF32 is the float32 form of nufft.Nufft23dU, over the C function of the Rust
// function nufft2_3d_u. It has the errors of nufft.Nufft23dU.
func Nufft23dUF32(points [][3]float32, modes []nufft.Complex[float32], shape [3]int, stdDev nufft.GridStdDev[float32], sign nufft.Sign, eps float32, out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], scratch []nufft.Complex[float32]) error {
	return gridU(2, flat3(points), modes, shape[:], stdDev, sign, eps, out, variance, scratch)
}

// Nufft3ScratchLen is the float64 form of nufft.Nufft3ScratchLen, over the C function of the Rust
// function nufft3_scratch_len. It has the errors of nufft.Nufft3ScratchLen.
func Nufft3ScratchLen(points [][]float64, targets [][]float64, eps float64) (int, error) {
	return nufft3ScratchLen(points, targets, eps)
}

// Nufft3ScratchLenF32 is the float32 form of nufft.Nufft3ScratchLen, over the C function of the Rust
// function nufft3_scratch_len. It has the errors of nufft.Nufft3ScratchLen.
func Nufft3ScratchLenF32(points [][]float32, targets [][]float32, eps float32) (int, error) {
	return nufft3ScratchLen(points, targets, eps)
}

// Nufft3 is the float64 form of nufft.Nufft3, over the C function of the Rust
// function nufft3. It has the errors of nufft.Nufft3.
func Nufft3(points [][]float64, strengths []nufft.Complex[float64], targets [][]float64, sign nufft.Sign, eps float64, out, scratch []nufft.Complex[float64]) error {
	return nufft3(points, strengths, targets, sign, eps, out, scratch)
}

// Nufft3F32 is the float32 form of nufft.Nufft3, over the C function of the Rust
// function nufft3. It has the errors of nufft.Nufft3.
func Nufft3F32(points [][]float32, strengths []nufft.Complex[float32], targets [][]float32, sign nufft.Sign, eps float32, out, scratch []nufft.Complex[float32]) error {
	return nufft3(points, strengths, targets, sign, eps, out, scratch)
}

// Nufft3U is the float64 form of nufft.Nufft3U, over the C function of the Rust
// function nufft3_u. It has the errors of nufft.Nufft3U.
func Nufft3U(points [][]float64, strengths []nufft.Complex[float64], targets [][]float64, stdDev nufft.GridStdDev[float64], sign nufft.Sign, eps float64, out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], scratch []nufft.Complex[float64]) error {
	return nufft3U(points, strengths, targets, stdDev, sign, eps, out, variance, scratch)
}

// Nufft3UF32 is the float32 form of nufft.Nufft3U, over the C function of the Rust
// function nufft3_u. It has the errors of nufft.Nufft3U.
func Nufft3UF32(points [][]float32, strengths []nufft.Complex[float32], targets [][]float32, stdDev nufft.GridStdDev[float32], sign nufft.Sign, eps float32, out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], scratch []nufft.Complex[float32]) error {
	return nufft3U(points, strengths, targets, stdDev, sign, eps, out, variance, scratch)
}

// Nufft1Batch is the float64 form of nufft.Nufft1Batch, over the C function of the Rust
// function nufft1_batch. It has the errors of nufft.Nufft1Batch.
func Nufft1Batch(points []float64, strengths []nufft.Complex[float64], setup nufft.BatchSetup[float64], out []nufft.Complex[float64], memory nufft.Memory[float64]) error {
	return batch(1, points, strengths, setup, out, memory)
}

// Nufft1BatchF32 is the float32 form of nufft.Nufft1Batch, over the C function of the Rust
// function nufft1_batch. It has the errors of nufft.Nufft1Batch.
func Nufft1BatchF32(points []float32, strengths []nufft.Complex[float32], setup nufft.BatchSetup[float32], out []nufft.Complex[float32], memory nufft.Memory[float32]) error {
	return batch(1, points, strengths, setup, out, memory)
}

// Nufft1BatchU is the float64 form of nufft.Nufft1BatchU, over the C function of the Rust
// function nufft1_batch_u. It has the errors of nufft.Nufft1BatchU.
func Nufft1BatchU(points []float64, strengths []nufft.Complex[float64], stdDev nufft.InputStdDev[float64], setup nufft.BatchSetup[float64], out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], memory nufft.Memory[float64]) error {
	return batchU(1, points, strengths, stdDev, setup, out, variance, memory)
}

// Nufft1BatchUF32 is the float32 form of nufft.Nufft1BatchU, over the C function of the Rust
// function nufft1_batch_u. It has the errors of nufft.Nufft1BatchU.
func Nufft1BatchUF32(points []float32, strengths []nufft.Complex[float32], stdDev nufft.InputStdDev[float32], setup nufft.BatchSetup[float32], out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], memory nufft.Memory[float32]) error {
	return batchU(1, points, strengths, stdDev, setup, out, variance, memory)
}

// Nufft2Batch is the float64 form of nufft.Nufft2Batch, over the C function of the Rust
// function nufft2_batch. It has the errors of nufft.Nufft2Batch.
func Nufft2Batch(points []float64, modes []nufft.Complex[float64], setup nufft.BatchSetup[float64], out []nufft.Complex[float64], memory nufft.Memory[float64]) error {
	return batch(2, points, modes, setup, out, memory)
}

// Nufft2BatchF32 is the float32 form of nufft.Nufft2Batch, over the C function of the Rust
// function nufft2_batch. It has the errors of nufft.Nufft2Batch.
func Nufft2BatchF32(points []float32, modes []nufft.Complex[float32], setup nufft.BatchSetup[float32], out []nufft.Complex[float32], memory nufft.Memory[float32]) error {
	return batch(2, points, modes, setup, out, memory)
}

// Nufft2BatchU is the float64 form of nufft.Nufft2BatchU, over the C function of the Rust
// function nufft2_batch_u. It has the errors of nufft.Nufft2BatchU.
func Nufft2BatchU(points []float64, modes []nufft.Complex[float64], stdDev nufft.InputStdDev[float64], setup nufft.BatchSetup[float64], out []nufft.Complex[float64], variance []nufft.ComplexVariance[float64], memory nufft.Memory[float64]) error {
	return batchU(2, points, modes, stdDev, setup, out, variance, memory)
}

// Nufft2BatchUF32 is the float32 form of nufft.Nufft2BatchU, over the C function of the Rust
// function nufft2_batch_u. It has the errors of nufft.Nufft2BatchU.
func Nufft2BatchUF32(points []float32, modes []nufft.Complex[float32], stdDev nufft.InputStdDev[float32], setup nufft.BatchSetup[float32], out []nufft.Complex[float32], variance []nufft.ComplexVariance[float32], memory nufft.Memory[float32]) error {
	return batchU(2, points, modes, stdDev, setup, out, variance, memory)
}
