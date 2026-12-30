local function total(p1, p2, p3)
	local sum = 0
	local v4 = p3 .. "!"
	local v5 = {}
	local createResult = vector.create(1, 2, 3)
	for k, v in p1 do
		sum += v.count * (p2 or 1)
		v5[k] = v.count > 1
	end
	local function show(sum2, ...)
		return v4 .. sum2, sum2 < sum
	end
	local v7 = function(p6)
		return tostring(p6)
	end
	local createResult2 = buffer.create(4)
	local thread = coroutine.create(function()
	end)
	local name = p1[1].name
	print(name, nil)
	print(show(sum), v7(1), #v5, createResult.x, buffer.len(createResult2), coroutine.status(thread))
	return sum
end
print(total({{name = "a", count = 2}}, nil, "t"))
