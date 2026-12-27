local v1 = 0
local function bump()
	v1 += 5
	return 1
end
local function product()
	local v2 = function()
		v1 = 1
		return 2
	end
	return v1 * v2()
end
local function sum()
	return v1 + bump()
end
local function most()
	return math.max(v1, bump())
end
local function text()
	return v1 .. bump()
end
local function list()
	local v3 = v1
	return {v3, bump()}
end
local v4 = {
	[0] = "zero",
	"one",
	[6] = "six",
	[11] = "eleven",
	[16] = "sixteen",
	[21] = "twenty-one"
}
local function item()
	return v4[bump()], v4
end
local function compared()
	local v5 = v1
	return bump() < 2 and v5 == bump()
end
print(product(), v1)
print(sum(), v1)
print(most(), v1)
print(text(), v1)
print(list()[1], v1)
print(item(), v1)
print(compared(), v1)
