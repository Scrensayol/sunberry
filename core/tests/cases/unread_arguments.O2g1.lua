local v1 = {}
local v2 = 0
local function report(amount, where, p3)
	table.insert(v1, "report")
	if p3 ~= "done" then
		table.insert(v1, "not done")
		return
	end
	v2 += amount
	table.insert(v1, where)
end
local v4 = {amount = 3, where = "here"}
local function finish()
	report(3, "here", "done")
	report()
	report()
end
report(v4.amount, v4.where, "done")
report(v4.amount, v4.where)
report(v4.amount, v4.where)
print(v2, table.concat(v1, ","))
