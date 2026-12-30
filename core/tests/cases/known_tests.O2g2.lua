local function run(a)
	print("always", a)
	local on = a > 1
	if on then
		print("on")
	end
	return a
end
local print2 = print
print("always", 1)
local v1
v1 = 1
print("always", 2)
print("on")
print2(v1, 2)
