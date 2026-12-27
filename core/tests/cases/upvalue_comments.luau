-- what the comments on functions say: upvalues that change, and by whom
local Players = game:GetService("Players")
local STEP, NAME = 5, "coins"
local count = 0
local cache = {}
local function nextId()
	count += STEP
	return count
end
local function setup(player, settings: { any })
	local joined = 0
	local connection
	connection = player.Changed:Connect(function(what)
		joined += 1
		if joined > STEP then connection:Disconnect() end
		cache[player] = { id = nextId(), name = NAME, settings = settings, what = what }
	end)
	return function() joined = 0 count = 0 end
end
Players.PlayerAdded:Connect(setup)
-- nil until it's given a value, and two functions of one name
local limit
local function full()
	return limit
end
print(full())
limit = 5
local mode = 0
do
	local function full() mode = 1 end
	print(full)
end
return { setup = setup, reset = function() count = nil end, mode = function() return mode end }
