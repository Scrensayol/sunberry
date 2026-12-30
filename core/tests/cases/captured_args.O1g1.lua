local value = 1
local function bump()
	value += 10
	return value
end
local max = math.max
local v1 = {}
function v1:show(...)
	return select("#", ...), ...
end
print(value, bump(), value)
print(math.max(value, bump()), value)
print(max(value, bump()), value)
print(v1:show(value, bump(), value))
print(tostring(value) .. tostring(bump()), value)
local v2 = {value, bump(), value}
print(v2[1], v2[2], v2[3])
print(value + bump(), value)
local print2, select2 = print, select
local i
i = 2
local v3 = value
print2(select2(i, v3, bump(), value))
