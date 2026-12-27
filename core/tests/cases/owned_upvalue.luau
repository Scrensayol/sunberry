-- helpers that change a variable and return something, inlined where that variable is declared
local count = 0
local function nextId()
	count += 1
	return count
end
print(nextId(), nextId())
local first = nextId()
print(first, count)

local at = 1
local function advance(from)
	at += 1
	return from
end
local seen = {}
for _ = 1, 3 do
	table.insert(seen, { from = at, to = advance(at) })
end
print(#seen, seen[3].from, seen[3].to, at)

local root = 1

do
local items = {"a", "b", false, "c"}
local i = 0
local function nextItem()
	i += 1
	return items[i]
end
while true do
	local item = nextItem()
	if not item then break end
	print("item", item)
end
print("stopped at", i)
end

local root = 1
local function chain()
	local function c0()
		root += 1
		local function c1()
			root += 1
			local function c2()
				root += 1
				local function c3()
					root += 1
					return root + 3
				end
				return c3() + 1
			end
			return c2() + 1
		end
		return c1() + 1
	end
	return c0()
end
print(chain(), chain(), root)
