local n = 0
local function bump()
	n += 5
	return 1
end
local function product()
	local a = n
	local v1 = function()
		n = 1
		return 2
	end
	return a * v1()
end
local function sum()
	local a = n
	return a + bump()
end
local function most()
	local a = n
	return math.max(a, bump())
end
local function text()
	local a = n
	return a .. bump()
end
local function list()
	local a = n
	return {a, bump()}
end
local t = {
	[0] = "zero",
	"one",
	[6] = "six",
	[11] = "eleven",
	[16] = "sixteen",
	[21] = "twenty-one"
}
local function item()
	return t[bump()], t
end
local function compared()
	local a = n
	return bump() < 2 and a == bump()
end
print(product(), n)
print(sum(), n)
print(most(), n)
print(text(), n)
print(list()[1], n)
print(t[bump()], n)
print(compared(), n)
