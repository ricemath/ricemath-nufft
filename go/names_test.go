package nufft

import (
	"io/fs"
	"os"
	"strings"
	"testing"
)

// These fields are fixed for the first release. A change breaks users who
// import the module path or who read the Ada crate metadata.
const (
	goModulePath = "ricemath.com/nufft"
	goPackage    = "nufft"
	adaCrate     = "ricemath_nufft"
	adaVersion   = "0.1.0"
	adaLicences  = "MIT OR Apache-2.0"
	adaAuthor    = "Kevin J. Rice"
)

// fileText reads a file of the repository. The test runs in go/, so the
// repository root is one level up.
func fileText(t *testing.T, path string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// tomlValue gives the text of the first line that starts with the key.
func tomlValue(t *testing.T, text, key string) string {
	t.Helper()
	for _, line := range strings.Split(text, "\n") {
		k, v, ok := strings.Cut(line, " = ")
		if ok && strings.TrimSpace(k) == key {
			return strings.Trim(strings.TrimSpace(v), `"`)
		}
	}
	t.Fatalf("key %q not found", key)
	return ""
}

func TestGoModulePath(t *testing.T) {
	first, _, _ := strings.Cut(fileText(t, "go/go.mod"), "\n")
	if want := "module " + goModulePath; first != want {
		t.Fatalf("go.mod first line = %q, want %q", first, want)
	}
}

func TestGoPackageName(t *testing.T) {
	if Version != "0.1.0" {
		t.Fatalf("Version = %q, want 0.1.0", Version)
	}
	if !strings.HasPrefix(fileText(t, "go/doc.go"), "// Package "+goPackage+" ") {
		t.Fatal("go/doc.go does not start with the package comment of " + goPackage)
	}
}

func TestAdaCrateFields(t *testing.T) {
	text := fileText(t, "ada/alire.toml")
	checks := map[string]string{
		"name":     adaCrate,
		"version":  adaVersion,
		"licenses": adaLicences,
	}
	for key, want := range checks {
		if got := tomlValue(t, text, key); got != want {
			t.Errorf("alire.toml %s = %q, want %q", key, got, want)
		}
	}
	if got := tomlValue(t, text, "authors"); got != "["+`"`+adaAuthor+`"`+"]" {
		t.Errorf("alire.toml authors = %q, want [%q]", got, adaAuthor)
	}
	if _, err := fs.Stat(os.DirFS(".."), "ada/src/"+adaCrate+".ads"); err != nil {
		t.Fatal(err)
	}
}
