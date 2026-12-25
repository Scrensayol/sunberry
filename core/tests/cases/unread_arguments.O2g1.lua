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
	table.insert(v1, "report")
	v2 += 3
	table.insert(v1, "here")
	report()
	report()
end
local amount2 = v4.amount
local where2 = v4.where
table.insert(v1, "report")
v2 += amount2
table.insert(v1, where2)
report(v4.amount, v4.where)
report(v4.amount, v4.where)
print(v2, table.concat(v1, ","))
