local Players = game:GetService("Players")
local v1 = 0
local v2 = {}
local function nextId()
	v1 += 5
	return v1
end
local function setup(player, p3)
	local v4 = 0
	local v5
	v5 = player.Changed:Connect(function(what)
		v4 += 1
		if v4 > 5 then
			v5:Disconnect()
		end
		v2[player] = {id = nextId(), name = "coins", settings = p3, what = what}
	end)
	return function()
		v4 = 0
		v1 = 0
	end
end
Players.PlayerAdded:Connect(setup)
local v6
local function full()
	return v6
end
print(full())
v6 = 5
local v7 = 0
local function full2()
	v7 = 1
end
print(full2)
return {
	setup = setup,
	reset = function()
		v1 = nil
	end,
	mode = function()
		return v7
	end
}
