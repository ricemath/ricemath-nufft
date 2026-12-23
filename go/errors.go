package nufft

import (
	"errors"
	"fmt"
)

// Sentinel errors, one for each variant of the Rust Error.
var (
	ErrInvalidInput = errors.New("invalid input")
	ErrLength       = errors.New("wrong length")
	ErrOverflow     = errors.New("overflow")
	ErrWrite        = errors.New("write error")
)

// InvalidInputError means that an argument breaks an input rule.
type InvalidInputError struct {
	Name, Reason string
}

func (e *InvalidInputError) Error() string { return e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// LengthError means that a slice has the wrong length.
type LengthError struct {
	Name            string
	Expected, Found int
}

func (e *LengthError) Error() string {
	return fmt.Sprintf("%s: length %d, expected %d", e.Name, e.Found, e.Expected)
}

// Is reports whether target is ErrLength.
func (e *LengthError) Is(target error) bool { return target == ErrLength }

// OverflowError means that a result does not fit in its type.
type OverflowError struct {
	Function string
}

func (e *OverflowError) Error() string { return e.Function + ": the value does not fit" }

// Is reports whether target is ErrOverflow.
func (e *OverflowError) Is(target error) bool { return target == ErrOverflow }

// WriteError means that the writer of the caller reported an error.
type WriteError struct{}

func (e *WriteError) Error() string { return "the writer reported an error" }

// Is reports whether target is ErrWrite.
func (e *WriteError) Is(target error) bool { return target == ErrWrite }
