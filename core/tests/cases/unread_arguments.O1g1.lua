local parts = {}
local v1 = 0
local function report(p2, p3, p4)
	table.insert(parts, "report")
	if p4 ~= "done" then
		table.insert(parts, "not done")
		return
	end
	v1 += p2
	table.insert(parts, p3)
end
local v5 = {amount = 3, where = "here"}
local function finish()
	report(3, "here", "done")
	report(3, "here", "early")
	report(3, "here", "late")
end
finish()
print(v1, table.concat(parts, ","))
