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
	report(3, "here", "done")
	report()
	report()
end
report(state.amount, state.where, "done")
report(state.amount, state.where)
report(state.amount, state.where)
print(total, table.concat(log, ","))
