local log = {}
local total = 0
local function report(amount, where, reason)
	table.insert(log, "report")
	if reason ~= "done" then
		table.insert(log, "not done")
		return
	end
	total += amount
	table.insert(log, where)
end
local state = {amount = 3, where = "here"}
local function finish()
	table.insert(log, "report")
	total += 3
	table.insert(log, "here")
	report()
	report()
end
local amount2 = state.amount
local where2 = state.where
table.insert(log, "report")
total += amount2
table.insert(log, where2)
report(state.amount, state.where)
report(state.amount, state.where)
print(total, table.concat(log, ","))
