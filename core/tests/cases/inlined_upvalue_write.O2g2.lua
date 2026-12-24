local calls = 0
local function bound(v)
	if __rosetta then
		return v
	end
	calls += 1
	return v
end
bound()
local v1 = 1
bound()
local v2 = 3
bound()
for i = v1, v2 do
	print("bounded", i)
end
print("bound calls", calls)
