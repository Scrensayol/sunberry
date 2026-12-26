--!strict
-- annotations the compiler couldn't have worked out itself: those come back, the others don't
type Item = { name: string, count: number }
local function total(items: { Item }, scale: number?, tag: string): number
	local sum: number = 0
	local label: string = tag .. "!"
	local flags: { boolean } = {}
	local pos = vector.create(1, 2, 3)
	for i, item in items do
		sum += item.count * (scale or 1)
		flags[i] = item.count > 1
	end
	local function show(n: number, ...: string): (string, boolean)
		return label .. n, sum > n
	end
	local cb: (number) -> string = function(x: number): string return tostring(x) end
	local b: buffer = buffer.create(4)
	local co: thread = coroutine.create(function() end)
	local first: string = items[1].name
	local seen: boolean? = nil
	print(first, seen)
	print(show(sum), cb(1), #flags, pos.x, buffer.len(b), coroutine.status(co))
	return sum
end
print(total({ { name = "a", count = 2 } }, nil, "t"))
