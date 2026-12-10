package diamond

import (
	"bytes"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s is empty", name)
		}
	}
}

// TestLicenceCopiesMatch checks that each copy in go/ equals the file at the repository root.
func TestLicenceCopiesMatch(t *testing.T) {
	for _, name := range licenceFiles {
		want := repoFile(t, name)
		got, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(want, got) {
			t.Errorf("go/%s differs from the root file %s", name, name)
		}
	}
}
