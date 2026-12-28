-- the same value can be asked for in many ways, and the code says which one it was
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
	local a = if state then state else fallback
	local b = state or fallback
	local c = (state == nil or state.count == 1) and tracked("c", fallback)
	local d = if state and (state.name or fallback) then state.name or fallback else fallback
	return a, b, c, d
end

local function named(kind)
	if kind ~= "number" and kind ~= "boolean" and kind ~= "nil" then
		return "other"
	end
	return if kind == "number" then true else false
end

for _, state in { false, { active = true, count = 1 }, { active = false, count = 20, name = "n" } } do
	local given = if state then state else nil
	print(ready(given))
	print(ready(given, 5))
	local a, b, c, d = pick(given, "f")
	print(a == b, c, d)
end
print(named("number"), named("boolean"), named("x"))
