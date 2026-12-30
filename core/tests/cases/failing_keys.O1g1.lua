local function show(...)
	print(...)
	return ...
end
local showResult = show(nil)
local success, result = pcall(function()
	local v1 = {x = 1, [showResult] = show("value")}
	print("made", v1)
end)
print(success)
local ok = pcall(function()
	local first = show("first")
	local v2 = {a = 1, [showResult] = 2, b = show("second"), c = first}
	print("made", v2)
end)
print(ok)
local ok2 = pcall(function()
	local v3 = {a = 1, [nil] = 2}
	show("third")
	v3.b = 2
	print(v3)
end)
print(ok2)
local ok3 = pcall(function()
	local v4 = {[1] = type(true) == "boolean", [(0 / 0)] = 5}
	print("after", nil)
	v4[1] = 2
	print(v4)
end)
print(ok3)
