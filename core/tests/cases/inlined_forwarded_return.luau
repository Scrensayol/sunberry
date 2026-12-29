-- a folded condition leaves a parameter's new value as the expression the helper returns
local function adjust(x, bump)
	if bump then
		x += 10
	end
	return x
end
local function raised(x)
	return adjust(x, true)
end
print(raised(1), raised(-3))
