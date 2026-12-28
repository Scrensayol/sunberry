local v1 = 0
local function bump()
	v1 += 5
	return 1
end
local function product()
	local v2 = v1
	local v3 = function()
		v1 = 1
		return 2
	end
	return v2 * v3()
end
local function sum()
	local v4 = v1
	return v4 + bump()
end
local function most()
	local v5 = v1
	return math.max(v5, bump())
end
local function text()
	local v6 = v1
	return v6 .. bump()
end
local function list()
	local v7 = v1
	return {v7, bump()}
end
local v8 = {
	[0] = "zero",
	"one",
	[6] = "six",
	[11] = "eleven",
	[16] = "sixteen",
	[21] = "twenty-one"
}
local function item()
	local v9 = v8
	return v9[bump()], v8
end
local function compared()
	local v10 = v1
	return bump() < 2 and v10 == bump()
end
print(product(), v1)
print(sum(), v1)
print(most(), v1)
print(text(), v1)
print(list()[1], v1)
print(v8[bump()], v1)
print(compared(), v1)
