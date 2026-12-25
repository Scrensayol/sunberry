-- an argument only the folded-away branch reads is still an argument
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
local state = { amount = 3, where = "here" }
local function finish()
	report(state.amount, state.where, "done")
	report(state.amount, state.where, "early")
	report(state.amount, state.where, "late")
end
finish()
print(total, table.concat(log, ","))
