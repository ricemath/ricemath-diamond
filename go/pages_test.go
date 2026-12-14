package diamond

import (
	"context"
	"flag"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var updatePages = flag.Bool("update-pages", false, "write the real output of each README example into README.md")

// pageExamples pairs each go block of README.md with the text block after it.
var pageExamples = regexp.MustCompile("```go\n([^`]*)```\n\n```text\n([^`]*)```")

const pageWrapper = `package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
%s}
`

// runPageExamples builds every go block of the README, runs it and returns the outputs.
func runPageExamples(t *testing.T, blocks []string) []string {
	t.Helper()
	root := filepath.Join("testdata", "pagecheck")
	if err := os.RemoveAll(root); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(root) })
	dirs := make([]string, 0, len(blocks))
	for i, code := range blocks {
		if !strings.HasPrefix(code, "package main") {
			code = fmt.Sprintf(pageWrapper, code)
		}
		dir := filepath.Join(root, fmt.Sprintf("p%02d", i))
		if err := os.MkdirAll(dir, 0o750); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(code), 0o600); err != nil {
			t.Fatal(err)
		}
		dirs = append(dirs, "./"+filepath.ToSlash(dir))
	}
	bin := filepath.Join(root, "bin")
	args := append([]string{"build", "-o", bin + string(os.PathSeparator)}, dirs...)
	if out, err := exec.CommandContext(context.Background(), "go", args...).CombinedOutput() //nolint:gosec // test runs the Go tool on generated page examples; err != nil {
		t.Fatalf("go build of the page examples failed: %v\n%s", err, out)
	}
	outputs := make([]string, 0, len(blocks))
	for i := range blocks {
		out, err := exec.CommandContext(context.Background(), filepath.Join(bin, fmt.Sprintf("p%02d", i))).CombinedOutput() //nolint:gosec // test runs the program it just built
		if err != nil {
			t.Fatalf("page example %d failed: %v\n%s", i+1, err, out)
		}
		outputs = append(outputs, string(out))
	}
	return outputs
}

// TestReadmeExamplesRun runs each example of README.md and compares its output with the page.
// Set RICEMATH_UPDATE_PAGES=1 to write the real output into the page.
func TestReadmeExamplesRun(t *testing.T) {
	readme := goFile(t, "README.md")
	found := pageExamples.FindAllStringSubmatch(readme, -1)
	// 2 programs in Quick start, and 23 function sections.
	if len(found) != 25 {
		t.Fatalf("README.md: %d go blocks with an output block, want 25", len(found))
	}
	blocks := make([]string, 0, len(found))
	for _, m := range found {
		blocks = append(blocks, m[1])
	}
	outputs := runPageExamples(t, blocks)
	if *updatePages {
		i := 0
		updated := pageExamples.ReplaceAllStringFunc(readme, func(s string) string {
			m := pageExamples.FindStringSubmatch(s)
			i++
			return "```go\n" + m[1] + "```\n\n```text\n" + outputs[i-1] + "```"
		})
		if err := os.WriteFile("README.md", []byte(updated), 0o600); err != nil {
			t.Fatal(err)
		}
		return
	}
	for i, m := range found {
		if m[2] != outputs[i] {
			t.Errorf("README.md example %d: page shows %q, program prints %q", i+1, m[2], outputs[i])
		}
	}
}

// TestReadmeEveryFunctionHasASection checks the section form of each function.
func TestReadmeEveryFunctionHasASection(t *testing.T) {
	readme := goFile(t, "README.md")
	sections := regexp.MustCompile("(?m)^### `(\\w+)`$").FindAllStringSubmatchIndex(readme, -1)
	if len(sections) != 23 {
		t.Fatalf("README.md: %d function sections, want 23", len(sections))
	}
	labels := []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"}
	for i, s := range sections {
		end := len(readme)
		if i+1 < len(sections) {
			end = sections[i+1][0]
		} else if k := strings.Index(readme[s[0]:], "\n## "); k >= 0 {
			end = s[0] + k
		}
		body := readme[s[0]:end]
		pos := 0
		for _, label := range labels {
			k := strings.Index(body[pos:], "- "+label)
			if k < 0 {
				t.Errorf("README.md: section %s lacks %s in order", readme[s[2]:s[3]], label)
				break
			}
			pos += k + 1
		}
	}
}
