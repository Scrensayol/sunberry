local function result(status, data, extra)
	return {status = status, data = data, extra = extra}
end
local function show(p1)
	print(p1.status, #p1.data, p1.extra)
end
show(result("success", {}))
show(result("failure", {1, 2}, 5))
local resultResult = result("later", {...}, "x")
resultResult.data[1] = 1
show(resultResult)
