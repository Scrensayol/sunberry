local parts = {}
local v1 = 0
local function report(amount, where, p2)
	table.insert(parts, "report")
	if p2 ~= "done" then
		table.insert(parts, "not done")
		return
	end
	v1 += amount
	table.insert(parts, where)
end
local v3 = {amount = 3, where = "here"}
local function finish()
	report(3, "here", "done")
	report()
	report()
end
report(v3.amount, v3.where, "done")
report(v3.amount, v3.where)
report(v3.amount, v3.where)
print(v1, table.concat(parts, ","))
