local function total(list, p1, p2)
	local count = 0
	local v3 = p2 .. "!"
	local v4 = {}
	local createResult = vector.create(1, 2, 3)
	for k, v in list do
		count += v.count * (p1 or 1)
		v4[k] = v.count > 1
	end
	local function show(count2, ...)
		return v3 .. count2, count2 < count
	end
	local v6 = function(p5)
		return tostring(p5)
	end
	local createResult2 = buffer.create(4)
	local co = coroutine.create(function()
	end)
	local name = list[1].name
	print(name, nil)
	print(show(count), v6(1), #v4, createResult.x, buffer.len(createResult2), coroutine.status(co))
	return count
end
print(total({{name = "a", count = 2}}, nil, "t"))
