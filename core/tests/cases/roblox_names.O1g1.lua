local class = {}
class.__index = class
function class.new(x)
	local self = setmetatable({x = x}, class)
	local v1 = setmetatable({x = -x}, class)
	self.peer = v1
	function self.get()
		return self.x + v1.x
	end
	return self
end
function class:clone()
	local v2 = setmetatable({x = self.x}, class)
	return v2
end
function class:spawner()
	return function(x)
		local v3 = setmetatable({x = self.x + x}, class)
		return v3
	end
end
local v4 = setmetatable({}, {__index = class})
v4.__index = v4
function v4.new(p5)
	local self = setmetatable(class.new(p5), v4)
	self.sub = true
	return self
end
local function signal()
	local v6 = {}
	return {
		Connect = function(_, fn)
			table.insert(v6, fn)
		end,
		Fire = function(_, ...)
			for _, v in v6 do
				v(...)
			end
		end
	}
end
local v7 = {PlayerAdded = signal(), Stepped = signal()}
local parts = {}
local function onStep(time, deltaTime)
	table.insert(parts, time + deltaTime)
end
v7.PlayerAdded:Connect(function(player)
	table.insert(parts, player .. " joined")
end)
v7.Stepped:Connect(onStep)
v7.PlayerAdded:Fire("luna")
v7.Stepped:Fire(1, 0.5)
local instance = {}
function instance:GetChildren()
	return {"a", "b", "c"}
end
for _, child in instance:GetChildren() do
	table.insert(parts, child)
end
for i, child in ipairs(instance:GetChildren()) do
	table.insert(parts, i .. child)
end
local v8, v9 = class.new(2), v4.new(5)
print(v8.get(), v8:clone().x, v8:spawner()(3).x, v9.sub, v9.get(), table.concat(parts, ","))
