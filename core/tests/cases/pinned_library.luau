-- a library in a local: with its value on the same line, the compiler works `^` out itself, and
-- rounds it another way than the VM does
local maths = math
local function cubed()
	return maths.abs(1.0000007) ^ 3
end
print(string.format("%.17g", cubed()))
