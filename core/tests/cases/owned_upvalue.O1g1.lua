local v1 = 0
local function nextId()
	v1 += 1
	return v1
end
print(nextId(), nextId())
local nextIdResult = nextId()
print(nextIdResult, v1)
local from = 1
local function advance(seconds)
	from += 1
	return seconds
end
local v2 = {}
for _ = 1, 3 do
	table.insert(v2, {from = from, to = advance(from)})
end
print(#v2, v2[3].from, v2[3].to, from)
local v3 = {"a", "b", false, "c"}
local v4 = 0
local function nextItem()
	v4 += 1
	return v3[v4]
end
while true do
	local nextItemResult = nextItem()
	if not nextItemResult then
		break
	end
	print("item", nextItemResult)
end
print("stopped at", v4)
local v5 = 1
local function chain()
	local function c0()
		v5 += 1
		local function c1()
			v5 += 1
			local function c2()
				v5 += 1
				local function c3()
					v5 += 1
					return v5 + 3
				end
				return c3() + 1
			end
			return c2() + 1
		end
		return c1() + 1
	end
	return c0()
end
print(chain(), chain(), v5)
