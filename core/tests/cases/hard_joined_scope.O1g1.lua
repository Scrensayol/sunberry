local v1 = {1, 2, 3}
while true do
	local removeResult = table.remove(v1)
	if not removeResult then
		break
	end
	print(removeResult, #v1)
end
local v2 = {"a", "b", false, "c"}
local v3 = 0
local function nextItem()
	v3 += 1
	return v2[v3]
end
while true do
	local nextItemResult = nextItem()
	if not nextItemResult then
		break
	end
	print("item", nextItemResult)
end
print("stopped at", v3)
while true do
	local v4 = {}
	local v5 = {10, 20, 30}
	if not __rosetta then
		while true do
			local removeResult = table.remove(v5, 1)
			if not removeResult then
				break
			end
			for _ = 1, 1 do
				table.insert(v4, function()
					return removeResult
				end)
			end
		end
		break
	end
end
print(fns[1](), fns[2](), fns[3]())
print("else", "outer")
local v6 = "inner"
print("then", "inner")
print("after", "outer")
local function classify(p7)
	local v8 = tonumber(p7)
	if v8 then
		return "number " .. v8 * 2
	end
	local matchResult = string.match(p7, "^%a+")
	if matchResult then
		return "word " .. matchResult
	end
	local name = string.match(p7, "^%p")
	if name then
		return "symbol " .. name
	end
	return "other"
end
for _ = 1, 1 do
	print(classify("21"), classify("hello world"), classify("!?"), classify("  "))
end
if __rosetta then
	return
end
local function lookup(p9, p10)
	local v11 = p9[p10]
	return if v11 then v11 .. "!" else "missing"
end
local target = {a = "x", b = "y"}
print(lookup(target, "a"), lookup(target, "z"))
local v12 = 0
while true do
	local v13 = v12 < 3 and v12
	if not v13 then
		break
	end
	v12 = v13 + 1
end
print("count", v12)
