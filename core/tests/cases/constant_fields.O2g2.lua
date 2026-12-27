local function result(status, data, extra)
	return {status = status, data = data, extra = extra}
end
local function show(r)
	print(r.status, #r.data, r.extra)
end
show(result("success", {}))
show(result("failure", {1, 2}, 5))
local r = result("later", {...}, "x")
r.data[1] = 1
show(r)
