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
local function line(text)
	return "<" .. (if check(text) then " " .. tostring(text) .. (check() and nil or "") else "") .. ">"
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
print(table.concat(parts, " "))
