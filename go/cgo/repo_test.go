//go:build cgo && ricemath_capi

package diamondcgo

import (
	"os"
	"path/filepath"
	"testing"
)

// repoFile reads the file rel of the repository (two folders above go/cgo).
// It skips the test, or fails it when RICEMATH_REPO_TESTS is 1, if the file does not exist.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join("..", "..", filepath.FromSlash(rel)))
	if err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: %v", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return data
}
