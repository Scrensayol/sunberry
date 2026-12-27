-- A variable read before a call that changes it, in a function that is pasted where the variable
-- is a local: Luau reads a local as late as it can, so the old value has to stay in one of its own
local n = 0
local function bump()
	n += 5
	return 1
end
local function product()
	local a = n
	return a * (function() n = 1; return 2 end)()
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
	return { a, bump() }
end
local t = { [0] = "zero", "one", [6] = "six", [11] = "eleven", [16] = "sixteen", [21] = "twenty-one" }
local function item()
	local a = t
	return a[bump()], t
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
print(item(), n)
print(compared(), n)
