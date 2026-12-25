local v1 = {}
local function check(p2)
	table.insert(v1, "check " .. tostring(p2))
	return if p2 == nil then false else p2 ~= ""
end
local v3 = setmetatable({}, {
	__tostring = function()
		table.insert(v1, "tostring")
		return "text"
	end
})
local function wrap(p4, p5, p6)
	if check(p5) then
		return p4 .. tostring(p5) .. (check(p6) and p6 or "")
	end
	return ""
end
local function line(p7)
	return "<" .. wrap(" ", p7) .. ">"
end
local function lines(p8, p9)
	return {wrap("a ", p8), line(p9), wrap("b ", p9, "!")}
end
print(line(v3), line(""), line(nil))
print(table.concat(lines(v3, 5), "|"))
print(table.concat(v1, " "))
