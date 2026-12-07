# demand-5a025f5d notes
Goal: fix gate failure ruff PLR0913/PLR0917 in tools/sverif/fresh_points.py without touching lint tables.
Plan: find functions with too many positional args, refactor to fewer args / keyword-only.
- refactored _extra_row to take case tuple; running gen + gate next
- fixed load_prefix __file__; generator reproduces tsv identically; running gate
