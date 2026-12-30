local Players = game:GetService("Players")
local v1 = 0
local v2 = {}
local function nextId()
	v1 += 5
	return v1
end
local function setup(player, settings)
	local v3 = 0
	local connection
	connection = player.Changed:Connect(function(what)
		v3 += 1
		if v3 > 5 then
			connection:Disconnect()
		end
		v2[player] = {id = nextId(), name = "coins", settings = settings, what = what}
	end)
	return function()
		v3 = 0
		v1 = 0
	end
end
Players.PlayerAdded:Connect(setup)
local v4
local function full()
	return v4
end
print(full())
v4 = 5
local v5 = 0
local function full()
	v5 = 1
end
print(full)
return {
	setup = setup,
	reset = function()
		v1 = nil
	end,
	mode = function()
		return v5
	end
}
