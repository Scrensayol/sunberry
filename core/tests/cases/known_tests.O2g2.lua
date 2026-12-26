local function run(a)
	print("always", a)
	local on = a > 1
	if on then
		print("on")
	end
	return a
end
local v1 = print
print("always", 1)
local v2
v2 = 1
print("always", 2)
print("on")
v1(v2, 2)
