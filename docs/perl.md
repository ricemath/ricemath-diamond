# Perl

The Perl module `Math::RiceMath::Diamond` is in the `perl/` folder of this repository. It is not in CPAN or in any other package registry.

## Build from a checkout

The module needs Perl 5.020 or newer and the CPAN module `FFI::Platypus`. It calls the Rust C library.
Build the C library first. Then build and test the module:

```sh
cargo build --release -p ricemath-diamond-capi
cd perl
perl Makefile.PL
make
make test
```

The Rust page of the library is [README.md](https://github.com/ricemath/ricemath-diamond/blob/main/README.md).
