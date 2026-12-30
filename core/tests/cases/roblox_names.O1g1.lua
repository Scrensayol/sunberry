local index = {}
index.__index = index
function index.new(x)
	local self = setmetatable({x = x}, index)
	local v1 = setmetatable({x = -x}, index)
	self.peer = v1
	function self.get()
		return self.x + v1.x
	end
	return self
end
function index:clone()
	local v2 = setmetatable({x = self.x}, index)
	return v2
end
function index:spawner()
	return function(p3)
		local v4 = setmetatable({x = self.x + p3}, index)
		return v4
	end
end
local v5 = setmetatable({}, {__index = index})
v5.__index = v5
function v5.new(p6)
	local self = setmetatable(index.new(p6), v5)
	self.sub = true
	return self
end
local function signal()
	local v7 = {}
	return {
		Connect = function(_, fn)
			table.insert(v7, fn)
		end,
		Fire = function(_, ...)
			for _, v in v7 do
				v(...)
			end
		end
	}
end
local Players = {PlayerAdded = signal(), Stepped = signal()}
local v8 = {}
local function onStep(time, deltaTime)
	table.insert(v8, time + deltaTime)
end
Players.PlayerAdded:Connect(function(player)
	table.insert(v8, player .. " joined")
end)
Players.Stepped:Connect(onStep)
Players.PlayerAdded:Fire("luna")
Players.Stepped:Fire(1, 0.5)
local v9 = {}
function v9:GetChildren()
	return {"a", "b", "c"}
end
for _, child in v9:GetChildren() do
	table.insert(v8, child)
end
for i, child in ipairs(v9:GetChildren()) do
	table.insert(v8, i .. child)
end
local index2, v10 = index.new(2), v5.new(5)
print(index2.get(), index2:clone().x, index2:spawner()(3).x, v10.sub, v10.get(), table.concat(v8, ","))
