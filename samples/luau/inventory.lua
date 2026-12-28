local v1 = {}
v1.__index = v1
local v2 = {
	sword = {weight = 8, stack = 1, value = 120},
	potion = {weight = 1, stack = 10, value = 25},
	arrow = {weight = 0.1, stack = 64, value = 1},
	shield = {weight = 12, stack = 1, value = 90}
}
function v1.new(capacity)
	local self = setmetatable({}, v1)
	self.capacity = capacity
	self.slots = {}
	self.weight = 0
	return self
end
local function round(weight, p3)
	local v4 = 10 ^ p3
	return math.floor(weight * v4 + 0.5) / v4
end
function v1:add(name, p5)
	local v6 = v2[name]
	if not v6 then
		return false, `unknown item {name}`
	end
	if self.weight + v6.weight * p5 > self.capacity then
		return false, `too heavy: {round(self.weight + v6.weight * p5, 1)} > {self.capacity}`
	end
	local v7 = p5
	for _, slot in self.slots do
		if slot.name == name and slot.count < v6.stack then
			local v8 = math.min(v6.stack - slot.count, v7)
			slot.count += v8
			v7 -= v8
			if v7 == 0 then
				break
			end
		end
	end
	while v7 > 0 do
		local v9 = math.min(v6.stack, v7)
		table.insert(self.slots, {name = name, count = v9})
		v7 -= v9
	end
	self.weight += v6.weight * p5
	return true
end
function v1:remove(p10, p11)
	for i = #self.slots, 1, -1 do
		local v12 = self.slots[i]
		if v12.name ~= p10 then
			continue
		end
		local v13 = math.min(v12.count, p11)
		v12.count -= v13
		p11 -= v13
		self.weight -= v2[p10].weight * v13
		if v12.count == 0 then
			table.remove(self.slots, i)
		end
		if p11 == 0 then
			return true
		end
	end
	return p11 == 0
end
function v1:report()
	local v14 = {}
	for _, slot in self.slots do
		v14[slot.name] = (v14[slot.name] or 0) + slot.count
	end
	local v15 = {}
	for v in v14 do
		table.insert(v15, v)
	end
	table.sort(v15, function(a, b)
		return v2[a].value * v14[a] > v2[b].value * v14[b]
	end)
	local v16 = {}
	for k, v in v15 do
		v16[k] = `{k}. {v} x{v14[v]} ({v2[v].value * v14[v]}g)`
	end
	return table.concat(v16, "\n"), round(self.weight, 2)
end
local v17 = v1.new(40)
print(v17:add("arrow", 150))
print(v17:add("potion", 12))
print(v17:add("sword", 1))
print(v17:add("shield", 3))
print(v17:add("wand", 1))
print(v17:remove("arrow", 70), v17:remove("potion", 20))
print(v17:report())
