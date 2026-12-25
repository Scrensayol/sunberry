-- a function made inside an `if` expression captures a variable that's set after it
local calls = {}
local function setup(flag, name)
	local clear
	local handlers = {
		onClear = if flag then function() clear() end else nil,
		name = name,
	}
	local count = 0
	clear = function()
		count += 1
		table.insert(calls, name .. count)
	end
	clear()
	local step = flag and function() return clear end or nil
	if handlers.onClear then
		handlers.onClear()
	end
	if step then
		step()()
	end
	return clear
end
setup(true, "a")()
setup(false, "b")()
print(table.concat(calls, " "))
