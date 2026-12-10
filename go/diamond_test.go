package diamond

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"ricemath.com/diamond/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := func() ([]byte, error) { return repoFile(t, "Cargo.toml"), nil }()
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatalf("Version %q differs from Cargo.toml", Version)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "j", Reason: "x"}
	noValue := &NoValueError{Reason: "r"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input j: x"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: r"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) {
			t.Fatalf("unexpected error behavior: %v", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	want := strings.Split("function variant case ints args error o scale k x", " ")
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read(filepath.Join("testdata", "fixtures", name))
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != 317 || !reflect.DeepEqual(table.Columns, want) {
			t.Fatalf("%s: rows=%d columns=%v", name, len(table.Rows), table.Columns)
		}
		for i, col := range want {
			if table.Col(col) != i {
				t.Fatalf("column %q", col)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureReaderEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", data)
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "bad":
			if err == nil {
				t.Fatal("accepted bad number")
			}
		default:
			if err != nil || !ok {
				t.Fatalf("%s: %v", field, err)
			}
			if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
				t.Fatalf("%s: %v", field, v)
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ";")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1;-", "1;"} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("accepted bad list %q", field)
		}
	}
}
