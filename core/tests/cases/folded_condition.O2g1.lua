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
	return "<" .. (if check(p7) then " " .. tostring(p7) .. (check() and nil or "") else "") .. ">"
end
local function lines(p8, p9)
	return {
		if check(p8) then "a " .. tostring(p8) .. (check() and nil or "") else "",
		line(p9),
		if check(p9) then "b " .. tostring(p9) .. (if check("!") then "!" else "") else ""
	}
end
print(
	line(v3),
	"<" .. (if check("") then " " .. tostring("") .. (check() and nil or "") else "") .. ">",
	"<" .. (if check() then " " .. tostring(nil) .. (check() and nil or "") else "") .. ">"
)
print(table.concat(lines(v3, 5), "|"))
print(table.concat(v1, " "))
