# Independent checks of every language, with missing tools treated as errors.
step "language lint: all folders"
sh tools/lint.sh --all
