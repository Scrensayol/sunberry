-- helpers that make tables: Luau puts the fields that are constant in a copy in with the table, so
-- the copy writes fewer than the helper does
local function result(status, data, extra)
	return { status = status, data = data, extra = extra }
end
local function show(r)
	print(r.status, #r.data, r.extra)
end
show(result("success", {}))
show(result("failure", { 1, 2 }, 5))
local r = result("later", { ... }, "x")
r.data[1] = 1
show(r)
