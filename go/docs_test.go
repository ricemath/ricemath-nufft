package nufft

import (
	"io/fs"
	"os"
	"strings"
	"testing"
)

const docsMarker = "<!-- expected output of go/example_test.go -->"

func readText(t *testing.T, path string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS("."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// markedCode gives the text between each docs:start and docs:end line, with
// the indentation removed.
func markedCode(src string) []string {
	var parts []string
	cur := make([]string, 0, 16)
	in := false
	for _, line := range strings.Split(src, "\n") {
		switch trimmed := strings.TrimSpace(line); {
		case trimmed == "// docs:start":
			in, cur = true, cur[:0]
		case trimmed == "// docs:end":
			in = false
			parts = append(parts, strings.Join(cur, "\n"))
		case in:
			cur = append(cur, strings.TrimPrefix(line, "\t"))
		}
	}
	return parts
}

// markedOutput gives the Output lines of the examples that have a docs:start
// line, in file order.
func markedOutput(src string) []string {
	var out []string
	for _, body := range strings.Split(src, "\nfunc ")[1:] {
		if !strings.Contains(body, "// docs:start") {
			continue
		}
		_, after, found := strings.Cut(body, "// Output:\n")
		if !found {
			continue
		}
		for _, line := range strings.Split(after, "\n") {
			if !strings.HasPrefix(line, "\t// ") {
				break
			}
			out = append(out, strings.TrimPrefix(line, "\t// "))
		}
	}
	return out
}

// fencedAfter gives the lines of the fenced block of the given kind that
// follows the first occurrence of after.
func fencedAfter(doc, after, kind string) ([]string, bool) {
	_, rest, found := strings.Cut(doc, after)
	if !found {
		return nil, false
	}
	_, block, found := strings.Cut(rest, "```"+kind+"\n")
	if !found {
		return nil, false
	}
	block, _, found = strings.Cut(block, "\n```")
	return strings.Split(block, "\n"), found
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readText(t, "../docs/go.md")
	src := readText(t, "example_test.go")
	parts := markedCode(src)
	if len(parts) != 2 {
		t.Fatalf("example_test.go has %d marked parts, expected 2", len(parts))
	}
	chunks := strings.Split(doc, "```go\n")[1:]
	blocks := make([]string, 0, len(chunks))
	for _, rest := range chunks {
		block, _, _ := strings.Cut(rest, "\n```")
		blocks = append(blocks, block)
	}
	for i, part := range parts {
		held := false
		for _, block := range blocks {
			if strings.Contains(block, part) {
				held = true
			}
		}
		if !held {
			t.Errorf("no go block of docs/go.md holds marked part %d:\n%s", i+1, part)
		}
	}
	want := markedOutput(src)
	if len(want) == 0 {
		t.Fatal("the marked examples have no Output lines")
	}
	got, ok := fencedAfter(doc, docsMarker, "text")
	if !ok {
		t.Fatalf("docs/go.md has no text block after %q", docsMarker)
	}
	for i := 0; i < max(len(got), len(want)); i++ {
		var g, w string
		if i < len(got) {
			g = got[i]
		}
		if i < len(want) {
			w = want[i]
		}
		if g != w {
			t.Errorf("output line %d: docs/go.md has %q, example_test.go has %q", i+1, g, w)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readText(t, "../docs/go.md")
	names := []string{
		"NewPolar", "Nudft1Direct", "Nudft1DirectU", "Nudft2Direct", "ScratchLen", "Nufft1",
		"Nufft1U", "Nufft2", "Nufft2U", "GridScratchLen", "Nufft12d", "Nufft12dU", "Nufft13d",
		"Nufft13dU", "Nufft22d", "Nufft22dU", "Nufft23d", "Nufft23dU", "Nufft1Batch",
		"Nufft1BatchU", "Nufft2Batch", "Nufft2BatchU", "Nufft3", "Nufft3ScratchLen", "Nufft3U",
	}
	if len(names) != 25 {
		t.Fatalf("the list has %d names, expected 25", len(names))
	}
	for _, name := range names {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("docs/go.md has a TODO")
	}
}
