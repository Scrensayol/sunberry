local v1 = {}
v1.__index = v1
function v1.new(x)
	local self = setmetatable({x = x}, v1)
	local v2 = setmetatable({x = -x}, v1)
	self.peer = v2
	function self.get()
		return self.x + v2.x
	end
	return self
end
function v1:clone()
	local v3 = setmetatable({x = self.x}, v1)
	return v3
end
function v1:spawner()
	return function(p4)
		local v5 = setmetatable({x = self.x + p4}, v1)
		return v5
	end
end
local v6 = setmetatable({}, {__index = v1})
v6.__index = v6
function v6.new(p7)
	local self = setmetatable(v1.new(p7), v6)
	self.sub = true
	return self
end
local function signal()
	local v8 = {}
	return {
		Connect = function(_, p9)
			table.insert(v8, p9)
		end,
		Fire = function(_, ...)
			for _, v in v8 do
				v(...)
			end
		end
	}
end
local v10 = {PlayerAdded = signal(), Stepped = signal()}
local v11 = {}
local function onStep(time, deltaTime)
	table.insert(v11, time + deltaTime)
end
v10.PlayerAdded:Connect(function(player)
	table.insert(v11, player .. " joined")
end)
v10.Stepped:Connect(onStep)
v10.PlayerAdded:Fire("luna")
v10.Stepped:Fire(1, 0.5)
local v12 = {}
function v12:GetChildren()
	return {"a", "b", "c"}
end
for _, child in v12:GetChildren() do
	table.insert(v11, child)
end
for i, child in ipairs(v12:GetChildren()) do
	table.insert(v11, i .. child)
end
local v13, v14 = v1.new(2), v6.new(5)
print(v13.get(), v13:clone().x, v13:spawner()(3).x, v14.sub, v14.get(), table.concat(v11, ","))
