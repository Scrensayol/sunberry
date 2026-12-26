local function total(items, scale: number?, tag: string)
	local sum = 0
	local label = tag .. "!"
	local flags = {}
	for i, item in items do
		sum += item.count * (scale or 1)
		flags[i] = item.count > 1
	end
	local function show(n: number, ...)
		return label .. n, n < sum
	end
	local cb = function(x: number)
		return tostring(x)
	end
	local b = buffer.create(4)
	local co = coroutine.create(function()
	end)
	local first = items[1].name
	print(first, nil)
	print(show(sum), cb(1), #flags, 1, buffer.len(b), coroutine.status(co))
	return sum
end
print(total({{name = "a", count = 2}}, nil, "t"))
