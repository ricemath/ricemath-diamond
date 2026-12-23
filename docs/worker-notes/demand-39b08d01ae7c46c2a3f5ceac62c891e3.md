Plan: loader reads native/<os>-<arch>/<file> from the jar; pom.xml; maven.yml; gate jar step; README.
Done: Native.java loader and PlatformTest, java/pom.xml, .github/workflows/maven.yml, gate.sh step, README via gen_readme.py.
Checked by hand: javac, javadoc, PlatformTest, ReplayTest from a classes dir holding native/linux-x86_64 with no property set.
Not run: the `jar` tool (needs approval here) and the full tools/gate.sh.
