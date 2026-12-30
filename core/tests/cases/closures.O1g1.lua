local function makeCounter(p1, p2)
	local v3 = p1
	return function()
		v3 += p2
		return v3
	end, function()
		v3 = p1
	end
end
local v4, v5 = makeCounter(10, 5)
print(v4(), v4())
v5()
print(v4())
local function memoize(Use)
	local v6 = {}
	return function(p7)
		local value = v6[p7]
		if value == nil then
			value = Use(p7)
			v6[p7] = value
		end
		return value
	end
end
local v8
v8 = memoize(function(p9)
	if p9 < 2 then
		return p9
	end
	return v8(p9 - 1) + v8(p9 - 2)
end)
print(v8(40))
local v10 = {}
for i = 1, 3 do
	v10[i] = function(p11)
		return p11 * i
	end
end
print(v10[2](21))
