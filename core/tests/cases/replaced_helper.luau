-- A small function kept under two names, one of which is replaced by a function that calls it.
-- From O2 its body is copied into the new one, and naming that call after the shared variable
-- would make the new function call itself.
local log = {}
local store = {}

function store.fetch(id, first, second, third)
	local base = function()
		first()
		second()
		third()
	end
	local cleanup = base
	if id then
		local stop = store.watch(id)
		cleanup = function()
			stop()
			base()
			log[id] = nil
		end
		log[id] = cleanup
	end
	return cleanup
end

function store.watch(id)
	return function()
		table.insert(log, "stop " .. id)
	end
end

local function say(text)
	return function()
		table.insert(log, text)
	end
end

store.fetch(nil, say("a"), say("b"), say("c"))()
store.fetch("x", say("d"), say("e"), say("f"))()
print(table.concat(log, ","), log.x)
