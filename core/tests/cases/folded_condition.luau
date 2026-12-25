-- `c and nil or k` still works c out, in its place among the other operands
local order = {}
local function check(v)
	table.insert(order, "check " .. tostring(v))
	return v ~= nil and v ~= ""
end
local text = setmetatable({}, { __tostring = function()
	table.insert(order, "tostring")
	return "text"
end })
local function wrap(before, value, after)
	return if check(value) then before .. tostring(value) .. (check(after) and after or "") else ""
end
local function line(value)
	return "<" .. wrap(" ", value) .. ">"
end
local function lines(value, other)
	return { wrap("a ", value), line(other), wrap("b ", other, "!") }
end
print(line(text), line(""), line(nil))
print(table.concat(lines(text, 5), "|"))
print(table.concat(order, " "))
