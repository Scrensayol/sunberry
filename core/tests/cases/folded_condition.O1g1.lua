local v1 = {}
local function check(checkArgs)
	table.insert(v1, "check " .. tostring(checkArgs))
	return checkArgs ~= nil and checkArgs ~= ""
end
local v2 = setmetatable({}, {
	__tostring = function()
		table.insert(v1, "tostring")
		return "text"
	end
})
local function wrap(callback, checkArgs, p3)
	return if check(checkArgs) then callback .. tostring(checkArgs) .. (check(p3) and p3 or "") else ""
end
local function line(checkArgs)
	return "<" .. wrap(" ", checkArgs) .. ">"
end
local function lines(text, checkArgs)
	return {wrap("a ", text), line(checkArgs), wrap("b ", checkArgs, "!")}
end
print(line(v2), line(""), line(nil))
print(table.concat(lines(v2, 5), "|"))
print(table.concat(v1, " "))
