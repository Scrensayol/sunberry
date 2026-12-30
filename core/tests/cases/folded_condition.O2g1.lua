local v1 = {}
local function check(text)
	table.insert(v1, "check " .. tostring(text))
	return text ~= nil and text ~= ""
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
local function line(p4)
	return "<" .. (if check(p4) then " " .. tostring(p4) .. (check() and nil or "") else "") .. ">"
end
local function lines(text, p5)
	return {
		if check(text) then "a " .. tostring(text) .. (check() and nil or "") else "",
		line(p5),
		if check(p5) then "b " .. tostring(p5) .. (if check("!") then "!" else "") else ""
	}
end
print(line(v2), line(""), "<" .. (if check() then " " .. tostring(nil) .. (check() and nil or "") else "") .. ">")
print(table.concat(lines(v2, 5), "|"))
print(table.concat(v1, " "))
