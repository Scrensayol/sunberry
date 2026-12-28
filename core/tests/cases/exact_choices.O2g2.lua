local function tracked(name, value)
	print("read", name)
	return value
end
local function ready(state, limit)
	local known = state ~= nil and state.active
	local value = if state ~= nil then state.count else nil
	local both = if state ~= nil and limit == nil then value else nil
	local small = value ~= nil and value < (limit or 10)
	return known, value, both, small
end
local function pick(state, fallback)
	local a = state or fallback
	local b = state or fallback
	local c = (state == nil or state.count == 1) and tracked("c", fallback)
	if state and (state.name or fallback) then
		return a, b, c, state.name or fallback
	end
	local d = fallback
	return a, b, c, d
end
local function named(kind)
	if kind ~= "number" and kind ~= "boolean" and kind ~= "nil" then
		return "other"
	end
	return if kind == "number" then true else false
end
for _, state in {false, {active = true, count = 1}, {active = false, count = 20, name = "n"}} do
	local given = state or nil
	print(ready(given))
	print(ready(given, 5))
	local a = given or "f"
	local b = given or "f"
	local c = (given == nil or given.count == 1) and tracked("c", "f")
	local d = if given then (if given.name then given.name or "f" else given.name or "f") else "f"
	local a2 = a
	local b2 = b
	local c2 = c
	local d2 = d
	print(a2 == b2, c2, d2)
end
print(named("number"), named("boolean"), named("other"))
