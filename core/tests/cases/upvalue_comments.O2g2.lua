local Players = game:GetService("Players")
local count = 0
local cache = {}
local function nextId()
	count += 5
	return count
end
local function setup(player, settings)
	local joined = 0
	local connection
	connection = player.Changed:Connect(function(what)
		joined += 1
		if joined > 5 then
			connection:Disconnect()
		end
		cache[player] = {id = nextId(), name = "coins", settings = settings, what = what}
	end)
	return function()
		joined = 0
		count = 0
	end
end
Players.PlayerAdded:Connect(setup)
return {
	setup = setup,
	reset = function()
		count = nil
	end
}
