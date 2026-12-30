local function total(list, p1: number?, p2: string)
	local count = 0
	local v3: string = p2 .. "!"
	local v4 = {}
	local createResult = vector.create(1, 2, 3)
	for k, v in list do
		count += v.count * (p1 or 1)
		v4[k] = v.count > 1
	end
	local function show(count2: number, ...)
		return v3 .. count2, count2 < count
	end
	local listener = function(p5: number)
		return tostring(p5)
	end
	local b = buffer.create(4)
	local co = coroutine.create(function()
	end)
	local name = list[1].name
	print(name, nil)
	print(show(count), listener(1), #v4, createResult.x, buffer.len(b), coroutine.status(co))
	return count
end
print(total({{name = "a", count = 2}}, nil, "t"))
