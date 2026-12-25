local v1 = {}
local v2 = 0
local function report(p3, p4, p5)
	table.insert(v1, "report")
	if p5 ~= "done" then
		table.insert(v1, "not done")
		return
	end
	v2 += p3
	table.insert(v1, p4)
end
local function finish()
	report(3, "here", "done")
	report(3, "here", "early")
	report(3, "here", "late")
end
finish()
print(v2, table.concat(v1, ","))
local v6 = {amount = 3, where = "here"}
