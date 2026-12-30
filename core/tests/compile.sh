#!/bin/sh
# Recompiles the snapshot cases' bytecode with Rosetta's Luau
# (https://github.com/Scrensayol/rosetta). Sources are the .luau files here and in
# luau-lifter/tests/cases; each is compiled at O1g1 and O2g2.
# Build Rosetta first (cargo build --release in its checkout); ROSETTA points at the binary,
# by default ../rosetta next to this repo.
set -e
root=$(cd "$(dirname "$0")/../.." && pwd)
rosetta=${ROSETTA:-$root/../rosetta/target/release/rosetta}
for source in "$root"/core/tests/cases/*.luau "$root"/luau-lifter/tests/cases/*.luau; do
	name=$(basename "$source" .luau)
	for profile in O1g1 O2g2; do
		"$rosetta" compile "$source" --profile "$profile" -o "$root/core/tests/cases/$name.$profile.luauc"
	done
done
for profile in O1g1 O2g2; do
	"$rosetta" compile "$root/core/tests/deep/nested_chain.luau" --profile "$profile" -o "$root/core/tests/deep/nested_chain.$profile.luauc"
done
for name in deep_nested_functions deep_elseif_chain deep_calls_seq deep_small_functions; do
	"$rosetta" compile "$root/core/tests/deep/$name.luau" --profile O2g2 -o "$root/core/tests/deep/$name.O2g2.luauc"
done
"$rosetta" compile "$root/core/tests/deep/deep_loops_seq.luau" --profile O1g1 -o "$root/core/tests/deep/deep_loops_seq.O1g1.luauc"
"$rosetta" compile "$root/core/tests/deep/nested_chain.luau" --profile O2g0 -o "$root/core/tests/refused/too_long.luauc"
# (at O0 nothing is folded, so a `return` is always one the source had)
for name in laid_out flattened known_tests; do
	"$rosetta" compile "$root/core/tests/cases/$name.luau" --profile O0g1 -o "$root/core/tests/cases/$name.O0g1.luauc"
done
# (as an obfuscator that leaves no NOPs would)
ROSETTA_TRANSFORM_OFF=nop "$rosetta" compile "$root/core/tests/cases/unmarked.luau" --profile O2g1+x6 -o "$root/core/tests/cases/unmarked.O2g1x6.luauc"
# (tests/classes needs a Luau with DebugLuauUserDefinedClasses on, which Rosetta's isn't)
# (only O2 without local names chains calls deep enough to run out of registers)
"$rosetta" compile "$root/core/tests/cases/deep_calls.luau" --profile O2g1 -o "$root/core/tests/cases/deep_calls.O2g1.luauc"
"$rosetta" compile "$root/core/tests/cases/unrolled.luau" --profile O2g1 -o "$root/core/tests/cases/unrolled.O2g1.luauc"
for name in changed_parameter value_before_call constant_fields reused_register; do
	"$rosetta" compile "$root/core/tests/cases/$name.luau" --profile O2g1 -o "$root/core/tests/cases/$name.O2g1.luauc"
done
# (the *v9 cases hold the bytecode version nearly all real scripts have, from the compiler of Luau
# 0.740, which gives no local the register of a dead one: Rosetta's is newer)
# (with the compiler's type info)
"$rosetta" compile "$root/core/tests/cases/typed_locals.luau" --profile O1g1+t1 -o "$root/core/tests/cases/typed_locals.O1g1t1.luauc"
"$rosetta" compile "$root/core/tests/cases/roblox_types.luau" --profile O1g1+t1 -o "$root/core/tests/cases/roblox_types.O1g1t1.luauc"
"$rosetta" compile "$root/core/tests/cases/proven_types.luau" --profile O1g1 -o "$root/core/tests/cases/proven_types.O1g1.luauc"
# (the hand_* cases have no source: their bytecode is written by hand, and no compiler makes it)
# the hard_* cases also keep the hostile tier's rewrite they were added for (name.O1g1x2.luauc is
# O1g1+x2, name.O2g1s4.luauc is O2g1+s4): Rosetta seeds each rewrite from the bytecode, so a new
# Rosetta may rewrite it apart
for bytecode in "$root"/core/tests/cases/hard_*.*[xs][0-9]*.luauc; do
	file=$(basename "$bytecode" .luauc)
	name=${file%%.*}
	profile=$(echo "${file#*.}" | sed 's/[xs]/+&/')
	"$rosetta" compile "$root/core/tests/cases/$name.luau" --profile "$profile" -o "$bytecode"
done
