# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Get the module

```sh
go get ricemath.com/diamond@latest
```

For a fixed version, use `go get ricemath.com/diamond@v0.1.1`.

## Import

```go
import "ricemath.com/diamond"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/diamond"
)

func main() { fmt.Println(diamond.Version) }
```

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository, which Go reads from 1.25.

## Offline builds

Run `go mod vendor` in your application. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond/go
go test ./...
```

The tests that need the repository run only in a clone.

## Maintainers

The folder cgo holds the optional package `diamondcgo`. It needs a C compiler and the static library of the Rust crate. Build it with the tag `ricemath_capi`.
