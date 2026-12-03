package diamond

import (
	"fmt"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(must(os.ReadFile("../docs/go.md")))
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
		code := strings.TrimSuffix(example[2], "\n")
		lines := strings.Split(code, "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, "\t")
		}
		if !strings.Contains(doc, "```go\n"+strings.Join(lines, "\n")+"\n```") {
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
	doc := string(must(os.ReadFile("../docs/go.md")))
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
	doc := string(must(os.ReadFile("../docs/go.md")))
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
