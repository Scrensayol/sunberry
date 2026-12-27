local v1 = 0
local function nextId()
	v1 += 1
	return v1
end
print(nextId(), nextId())
local v2 = nextId()
print(v2, v1)
local v3 = 1
local function advance(p4)
	v3 += 1
	return p4
end
local v5 = {}
for _ = 1, 3 do
	table.insert(v5, {from = v3, to = advance(v3)})
end
print(#v5, v5[3].from, v5[3].to, v3)
local v6 = {"a", "b", false, "c"}
local v7 = 0
local function nextItem()
	v7 += 1
	return v6[v7]
end
while true do
	local v8 = nextItem()
	if not v8 then
		break
	end
	print("item", v8)
end
print("stopped at", v7)
local v9 = 1
local function chain()
	local function c0()
		v9 += 1
		local function c1()
			v9 += 1
			local function c2()
				v9 += 1
				local function c3()
					v9 += 1
					return v9 + 3
				end
				return c3() + 1
			end
			return c2() + 1
		end
		return c1() + 1
	end
	return c0()
end
print(chain(), chain(), v9)
