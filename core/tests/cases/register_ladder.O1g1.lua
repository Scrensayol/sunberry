local function classify(p1, p2)
	if p1 == "num" then
		local v3 = p2 * 2
		local v4 = v3 / 4
		print(v3, v4, v3 - v4)
		return p1
	end
	if p1 == "str" then
		local v5 = tostring(p2)
		local v6 = #v5
		print(v5 .. "!", v6, v6 + 1)
		return p1
	end
	if p1 == "tab" then
		local v7 = {p2, p2 + 1}
		local v8 = v7[#v7]
		print(#v7, v8, v8 * 2)
		return p1
	end
	local v9 = p2 > 3
	local v10 = if v9 then "big" else "small"
	print(v9, v10, v10)
	return p1
end
for _, v in {"num", "str", "tab", "x"} do
	print(classify(v, 5))
end
