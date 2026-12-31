#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin" "$HOME/.local/go/bin" "$HOME/go/bin"; do
    PATH="$PATH:$place"
done
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
PATH="$JS/.bin:$PATH"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export GOMAXPROCS=2
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin || return 1
    git diff --name-only HEAD || return 1
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

require_tool() {
    command -v "$1" >/dev/null 2>&1 || { echo "lint: required tool $1 is not installed"; return 1; }
}

lint_capi() {
    for tool in gcc g++ cc c++ clang-tidy cppcheck; do require_tool "$tool" || return 1; done
    C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
    for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null || return 1; done
    for h in $C_HEADERS; do
        echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c - || return 1
        echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ - || return 1
    done
    printf '#include "ricemath_diamond.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c - || return 1
    printf '#include "ricemath_diamond.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ - || return 1
    [ -n "$C_FILES" ] || return 0
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

type_check() { # each TypeScript project below the folder
    require_tool tsc || return 1
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    require_tool node || return 1
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    type_check wasm || return 1
    [ ! -d wasm/js ] || tsc -p tools/lint/tsconfig.lint.json
}

lint_go() {
    for tool in go gofmt gofumpt goimports staticcheck golangci-lint; do require_tool "$tool" || return 1; done
    for tool in gofmt gofumpt goimports; do
        out=$("$tool" -l go) || return 1
        if [ -n "$out" ]; then printf '%s\n' "$out"; return 1; fi
    done
    # The ricemath_capi checks need the compiled library and stay in the gate.
    (export STATICCHECK_CACHE="${STATICCHECK_CACHE:-$OUT/staticcheck}"
     cd go && CGO_ENABLED=0 go vet ./... && CGO_ENABLED=0 staticcheck ./... && CGO_ENABLED=0 golangci-lint run ./...)
}

lint_r() {
    require_tool Rscript || return 1
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    for tool in javac javadoc; do require_tool "$tool" || return 1; done
    JAVA_OUT="$OUT/java"
    mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/test-classes" "$JAVA_OUT/doc" || return 1
    javac --release 22 -Xlint:all -Werror -d "$JAVA_OUT/classes" java/src/main/java/com/ricemath/diamond/*.java || return 1
    javadoc -Xdoclint:all -Werror -quiet --release 22 -d "$JAVA_OUT/doc" java/src/main/java/com/ricemath/diamond/*.java || return 1
    javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/test-classes" java/src/test/java/*.java || return 1
    javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/platform-classes" java/src/test/java/com/ricemath/diamond/PlatformTest.java
}

lint_csharp() {
    require_tool dotnet || return 1
    export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
    printf '<configuration><packageSources><clear /></packageSources></configuration>\n' > "$OUT/empty-nuget.config"
    dotnet restore csharp/tests/RiceMath.Diamond.Tests.csproj --configfile "$OUT/empty-nuget.config" || return 1
    dotnet format csharp/tests/RiceMath.Diamond.Tests.csproj --verify-no-changes --no-restore
}

lint_fortran() { # a file waits until the modules that it uses exist
    require_tool gfortran || return 1
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostics" || wait="$wait $f"
        done
        [ "$wait" != " $todo" ] && [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostics" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    require_tool cobc || return 1
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    for tool in perlcritic perltidy podchecker; do require_tool "$tool" || return 1; done
    perlcritic --profile perl/.perlcriticrc $(files perl '*.pm' '*.t' '*.pl' Makefile.PL) || return 1
    if grep -rnE '##[[:space:]]*no critic' perl --include='*.pm' --include='*.t' --include='*.pl' --include=Makefile.PL | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
        echo "a no critic line needs a named policy and ' -- ' reason"; return 1
    fi
    for f in $(files perl '*.pm'); do
        pod_rc=0
        pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || pod_rc=$?
        printf '%s\n' "$pod_out"
        test "$pod_rc" -eq 0 || return 1
        if printf '%s\n' "$pod_out" | grep -E '^\*\*\* (ERROR|WARNING)' >/dev/null; then
            echo "podchecker reported an error or warning in $f"; return 1
        fi
    done
    for f in $(files perl '*.pm' '*.t' '*.pl' Makefile.PL); do
        perltidy --profile=perl/.perltidyrc -st "$f" > "$OUT/perltidy" || return 1
        diff -u "$f" "$OUT/perltidy" || return 1
    done
}

lint_matlab() {
    for tool in mh_style mh_lint mh_metric gcc mkoctfile clang-tidy cppcheck; do require_tool "$tool" || return 1; done
    bad=$(grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^ ]' || true)
    bad="$bad$(grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([^,]+,[^,]+,[^,)]*[A-Za-z]' || true)"
    if [ -n "$bad" ]; then printf 'lint exception without a reason:\n%s\n' "$bad"; return 1; fi
    for t in mh_style mh_lint mh_metric; do
        if "$t" --help | grep -q -- '--ci'; then "$t" --ci matlab || return 1
        else "$t" matlab || return 1; fi
    done
    OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)" || return 1
    M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
    gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null || return 1
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC" || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$OCT_INC" matlab/src/mex_core.c
}

lint_excel() {
    for tool in tsc eslint prettier; do require_tool "$tool" || return 1; done
    tsc -p excel/tsconfig.json --noEmit || return 1
    tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS/@types" excel/tests/*.test.ts || return 1
    bad=$(grep -rnE '(^|[[:space:]])(//|/\*)[[:space:]]*eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+(, *[@A-Za-z0-9_/-]+)* -- [^[:space:]]' || true)
    if [ -n "$bad" ]; then printf 'lint exception needs a rule and reason:\n%s\n' "$bad"; return 1; fi
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests || return 1
    prettier --config excel/package.json --check excel
}

lint_xll() {
    for tool in x86_64-w64-mingw32-gcc clang-tidy cppcheck; do require_tool "$tool" || return 1; done
    XLL_SYS=$(x86_64-w64-mingw32-gcc -print-sysroot) || return 1
    if [ -z "$XLL_SYS" ]; then XLL_SYS=/usr/x86_64-w64-mingw32; fi
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS/include" || return 1
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c
}

lint_kotlin() {
    require_tool kotlinc || return 1
    [ -d "$OUT/java/classes" ] || lint_java || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java/classes" -d "$OUT/kotlin" \
        kotlin/src/main/kotlin/com/ricemath/diamond/kotlin/*.kt kotlin/src/test/kotlin/TestMain.kt
}

lint_php() {
    require_tool php || return 1
    for f in $(files php '*.php'); do php -l "$f" >/dev/null || return 1; done
}

lint_swift() {
    require_tool swiftc || return 1
    for f in $(files swift '*.swift'); do swiftc -frontend -parse -warnings-as-errors "$f" || return 1; done
}

lint_vb() {
    require_tool dotnet || return 1
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

lint_language() {
    function=$1
    [ "$1" != excel-xll ] || function=xll
    (lint_"$function") >"$OUT/$1.txt" 2>&1 || { cat "$OUT/$1.txt"; echo "lint: $1 has findings"; touch "$OUT/red"; }
    echo "lint: $1 is done"
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") changes=$(changed) || exit 1; selected=$(printf '%s\n' "$changes" | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
# XLL analysis can overlap the sequential checks, with at most two language checks active.
xll_pid=
if [ "${1-}" != --list ] && [ -d excel-xll ] && printf '%s\n' $selected | grep -qx excel-xll; then
    (lint_language excel-xll) &
    xll_pid=$!
fi
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    [ "$language" != excel-xll ] || continue
    lint_language "$language"
done
[ -z "$xll_pid" ] || wait "$xll_pid" || exit 1
test ! -e "$OUT/red"
