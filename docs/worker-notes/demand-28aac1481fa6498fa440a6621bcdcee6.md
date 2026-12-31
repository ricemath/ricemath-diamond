I will inspect the declared gate and its called scripts, then add fail-fast checks for required tools.
I will preserve checks for absent repository content and the standalone crate test behavior.
I will add focused missing-tool regression tests and run them without invoking the whole gate.
The merge checks must validate the complete gate because this session forbids running it.
Inspected gate prerequisites and called language scripts; found several silent skips and an incomplete early tool list. Next: add regression cases before implementation.
Added the early aggregate prerequisite function, mandatory target/module checks, and explicit missing-tool errors in called scripts. Regression cases now assert the new diagnostic and multiple missing tools.
