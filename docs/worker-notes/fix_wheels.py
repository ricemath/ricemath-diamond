import subprocess, re
old = subprocess.check_output(["git", "show", "HEAD:.github/workflows/wheels.yml"], text=True)
new = open(".github/workflows/wheels.yml", encoding="utf-8").read()
pub_old = old[old.index("\n  publish:"):]
new = new[: new.index("\n  publish:")] + pub_old
new = new.replace('    tags: ["py-v*"]\n', '    tags:\n      - "py-v*"\n')
new = re.sub(r"          lib=\$\(find target/capi.*\n", "", new)
new = new.replace("  workflow_dispatch:\n", "  workflow_dispatch:\n", 1)
open(".github/workflows/wheels.yml", "w", encoding="utf-8", newline="\n").write(new)
