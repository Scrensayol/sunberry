local parts = {}
local function check(p1)
	table.insert(parts, "check " .. tostring(p1))
	return p1 ~= nil and p1 ~= ""
end
local v2 = setmetatable({}, {
	__tostring = function()
		table.insert(parts, "tostring")
		return "text"
	end
})
local function wrap(p3, value, p4)
	return if check(value) then p3 .. tostring(value) .. (check(p4) and p4 or "") else ""
end
local function line(p5)
	return "<" .. wrap(" ", p5) .. ">"
end
local function lines(text, p6)
	return {wrap("a ", text), line(p6), wrap("b ", p6, "!")}
end
print(line(v2), line(""), line(nil))
print(table.concat(lines(v2, 5), "|"))
print(table.concat(parts, " "))
