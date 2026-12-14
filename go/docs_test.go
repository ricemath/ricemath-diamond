package diamond

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("example_test.go")))
	for _, failure := range docsExampleFailures(doc, source) {
		t.Error(failure)
	}
}

func docsExampleFailures(doc, source string) []string {
	pattern := regexp.MustCompile(`(?ms)^func (Example\w+)\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n((?:\t//[^\n]*\n)+)\}`)
	examples := pattern.FindAllStringSubmatch(source, -1)
	if len(examples) != 2 {
		return []string{fmt.Sprintf("example_test.go: got %d marked examples, want 2", len(examples))}
	}
	var failures []string
	var output strings.Builder
	for _, example := range examples {
		code := strings.TrimPrefix(strings.ReplaceAll(example[2], "\n\t", "\n"), "\t")
		if !strings.Contains(doc, "```go\n"+code+"```") {
			failures = append(failures, "docs/go.md: missing code block for "+example[1])
		}
		for _, line := range strings.Split(strings.TrimSuffix(example[3], "\n"), "\n") {
			output.WriteString(strings.TrimPrefix(line, "\t// ") + "\n")
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, rest, found := strings.Cut(doc, marker)
	if !found {
		return append(failures, "docs/go.md: missing expected output marker and text block")
	}
	actual, _, closed := strings.Cut(rest, "```")
	if !closed {
		return append(failures, "docs/go.md: unclosed expected output block")
	}
	firstLine := strings.Count(doc[:len(doc)-len(rest)], "\n") + 1
	wantLines := strings.Split(strings.TrimSuffix(output.String(), "\n"), "\n")
	gotLines := strings.Split(strings.TrimSuffix(actual, "\n"), "\n")
	for i := 0; i < max(len(wantLines), len(gotLines)); i++ {
		want, got := get(wantLines, i), get(gotLines, i)
		if want != got {
			failures = append(failures, fmt.Sprintf("docs/go.md:%d: output line %d: got %q, want %q", firstLine+i, i+1, got, want))
		}
	}
	return failures
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	mapping := string(must(os.ReadFile("witness_test.go")))
	pattern := regexp.MustCompile(`"[a-z_]+": ([A-Z]\w+)\[float64\]`)
	functions := pattern.FindAllStringSubmatch(mapping, -1)
	if len(functions) != 37 {
		t.Fatalf("Go port map has %d functions, want 37", len(functions))
	}
	for _, function := range functions {
		if !strings.Contains(doc, "`"+function[1]+"`") {
			t.Errorf("docs/go.md: missing %s", function[1])
		}
	}
}

func TestDocsGoDetectsOutputChanges(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("example_test.go")))
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	prefix, output, found := strings.Cut(doc, marker)
	if !found {
		t.Fatal("missing output block")
	}
	line, _, found := strings.Cut(output, "\n")
	if !found {
		t.Fatal("missing first output line")
	}
	lineNumber := strings.Count(prefix+marker, "\n") + 1
	changed := prefix + marker + strings.Replace(output, line, "changed output", 1)
	failures := docsExampleFailures(changed, source)
	location := fmt.Sprintf("docs/go.md:%d: output line 1:", lineNumber)
	if len(failures) != 1 || !strings.Contains(failures[0], location) || !strings.Contains(failures[0], line) {
		t.Fatalf("expected mismatch naming line %d and %q, got %v", lineNumber, line, failures)
	}
}

var readmeSections = []string{"# diamond, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"}

func goFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme := goFile(t, "README.md")
	pos := 0
	for _, heading := range readmeSections {
		i := strings.Index(readme[pos:], "\n"+heading+"\n")
		if i < 0 && pos == 0 && strings.HasPrefix(readme, heading+"\n") {
			i = -1
		} else if i < 0 {
			t.Fatalf("README.md: heading %q missing or out of order", heading)
		}
		pos += i + 1 + len(heading)
	}
}

// readmeExampleFailures compares the README example and output with example_test.go.
func readmeExampleFailures(readme, source string) []string {
	pattern := regexp.MustCompile(`(?ms)^func Example\w+\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n((?:\t//[^\n]*\n)+)\}`)
	m := pattern.FindStringSubmatch(source)
	if m == nil {
		return []string{"example_test.go: no marked example"}
	}
	var failures []string
	_, rest, _ := strings.Cut(readme, "```go\n")
	program, _, _ := strings.Cut(rest, "```")
	_, body, _ := strings.Cut(program, "func main() {\n")
	body = strings.TrimSuffix(body, "}\n")
	if body != m[1] {
		failures = append(failures, "README.md: go block does not hold the first marked example")
	}
	_, rest, _ = strings.Cut(readme, "```text\n")
	actual, _, _ := strings.Cut(rest, "```")
	firstLine := strings.Count(readme[:len(readme)-len(rest)], "\n") + 1
	var want []string
	for _, line := range strings.Split(strings.TrimSuffix(m[2], "\n"), "\n") {
		want = append(want, strings.TrimPrefix(line, "\t// "))
	}
	got := strings.Split(strings.TrimSuffix(actual, "\n"), "\n")
	for i := 0; i < max(len(want), len(got)); i++ {
		if get(want, i) != get(got, i) {
			failures = append(failures, fmt.Sprintf("README.md:%d: output line %d: got %q, want %q", firstLine+i, i+1, get(got, i), get(want, i)))
		}
	}
	return failures
}

func TestReadmeHoldsTheExample(t *testing.T) {
	for _, failure := range readmeExampleFailures(goFile(t, "README.md"), goFile(t, "example_test.go")) {
		t.Error(failure)
	}
}

func TestReadmeDetectsOutputChanges(t *testing.T) {
	readme := goFile(t, "README.md")
	changed := strings.Replace(readme, "J[0]:", "X[0]:", 1)
	failures := readmeExampleFailures(changed, goFile(t, "example_test.go"))
	if len(failures) == 0 || !strings.Contains(failures[len(failures)-1], "README.md:") {
		t.Fatalf("expected a failure naming a line, got %v", failures)
	}
}

func TestDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md", "CHANGELOG.md"} {
		for _, m := range link.FindAllStringSubmatch(goFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
			} else if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	log := goFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", m, Version)
	}
	if !strings.Contains(log, "go/v<version>") {
		t.Error("CHANGELOG.md: tag form go/v<version> missing")
	}
}

func TestNoReplaceLine(t *testing.T) {
	module := "ricemath.com/" + "diamond"
	old := "github.com/ricemath/ricemath-diamond" + "-rust/go"
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || strings.HasSuffix(path, ".tsv") {
			return err
		}
		text := string(must(fs.ReadFile(os.DirFS("."), path)))
		for _, line := range strings.Split(text, "\n") {
			if strings.Contains(line, "replace "+module) || strings.HasPrefix(strings.TrimSpace(line), "replace") && strings.Contains(line, module) {
				t.Errorf("%s: replace line for the module: %q", path, line)
			}
		}
		if strings.Contains(text, old) {
			t.Errorf("%s: names %s", path, old)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
