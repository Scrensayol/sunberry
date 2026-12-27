local function result(status, data, extra)
	return {status = status, data = data, extra = extra}
end
local function show(p1)
	print(p1.status, #p1.data, p1.extra)
end
show(result("success", {}))
show(result("failure", {1, 2}, 5))
local v2 = result("later", {...}, "x")
v2.data[1] = 1
show(v2)
