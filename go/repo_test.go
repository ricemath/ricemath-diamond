package diamond

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoPath returns the path of rel from the repository root (the parent folder of go/).
// It skips the test, or fails it when RICEMATH_REPO_TESTS is 1, if rel does not exist.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go", "go.mod")); err == nil {
			path := filepath.Join(dir, filepath.FromSlash(rel))
			if _, err := os.Stat(path); err == nil {
				return path
			}
			break
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			break
		}
		dir = parent
	}
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found in the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
	return ""
}

// repoFile reads the file rel of the repository.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return data
}

// repoDir returns the folder rel of the repository as a file system.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

// TestFixtureCopiesMatch checks that go/testdata/fixtures equals tests/fixtures of the repository.
func TestFixtureCopiesMatch(t *testing.T) {
	root := repoDir(t, "tests/fixtures")
	entries, err := os.ReadDir("testdata/fixtures")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		want, err := fs.ReadFile(root, entry.Name())
		if err != nil {
			t.Fatal(err)
		}
		got, err := os.ReadFile(filepath.Join("testdata", "fixtures", entry.Name()))
		if err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(want, got) {
			t.Errorf("%s differs from tests/fixtures/%s", entry.Name(), entry.Name())
		}
	}
}
