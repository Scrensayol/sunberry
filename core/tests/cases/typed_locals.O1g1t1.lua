local function total(p1, p2: number?, p3: string)
	local v4 = 0
	local v5: string = p3 .. "!"
	local v6 = {}
	local v7 = vector.create(1, 2, 3)
	for k, v in p1 do
		v4 += v.count * (p2 or 1)
		v6[k] = v.count > 1
	end
	local function show(p8: number, ...)
		return v5 .. p8, p8 < v4
	end
	local v10 = function(p9: number)
		return tostring(p9)
	end
	local v11 = buffer.create(4)
	local v12 = coroutine.create(function()
	end)
	local name = p1[1].name
	print(name, nil)
	print(show(v4), v10(1), #v6, v7.x, buffer.len(v11), coroutine.status(v12))
	return v4
end
print(total({{name = "a", count = 2}}, nil, "t"))
