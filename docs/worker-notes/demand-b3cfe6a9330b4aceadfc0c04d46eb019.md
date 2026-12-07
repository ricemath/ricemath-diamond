Cleared gocritic paramTypeCombine, unnamedResult, filepathJoin in 5 Go files; go test ./... passes (cgo needs cargo build --release).
Left: dupImport on go/cgo/diamondcgo.go (import "C" vs "unsafe") is a cgo false positive; only a nolint would silence it and that raises the baseline.
baseline.txt has no go entries; the repo golangci config reports 0 issues, so no baseline change.
