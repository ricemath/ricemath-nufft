package nufft

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

// The Go module is published from go/, so go/ holds its own copy of each licence file.
func TestLicenceFilesEqualRoot(t *testing.T) {
	repo := os.DirFS("..")
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		own, err := fs.ReadFile(repo, "go/"+name)
		if err != nil {
			t.Fatalf("go/%s is missing: %v", name, err)
		}
		root, err := fs.ReadFile(repo, name)
		if err != nil {
			t.Fatalf("root %s is missing: %v", name, err)
		}
		if !bytes.Equal(own, root) {
			t.Errorf("go/%s differs from the root file", name)
		}
	}
}

func TestModulePath(t *testing.T) {
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.HasPrefix(mod, []byte("module ricemath.com/nufft\n")) {
		t.Errorf("go.mod must start with module ricemath.com/nufft")
	}
}
