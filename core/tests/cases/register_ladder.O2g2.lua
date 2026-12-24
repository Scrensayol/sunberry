local function classify(kind, n)
	if kind == "num" then
		local total = n * 2
		local half = total / 4
		print(total, half, total - half)
		return kind
	end
	if kind == "str" then
		local text = tostring(n)
		local len = #text
		print(text .. "!", len, len + 1)
		return kind
	end
	if kind == "tab" then
		local list = {n, n + 1}
		local last = list[#list]
		print(#list, last, last * 2)
		return kind
	end
	local flag = n > 3
	local note = if flag then "big" else "small"
	print(flag, note, note)
	return kind
end
for _, k in {"num", "str", "tab", "x"} do
	print((classify(k, 5)))
end
