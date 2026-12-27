-- What the dashboard's Options page shows, decompiled the way someone set it up.
-- sample.luauc is this at -O1 -g1 -t1.
local Players = game:GetService("Players")
local MAX_VISITS = 5

local Greeter = {}
Greeter.__index = Greeter

function Greeter.new(greeting: string)
	local self = setmetatable({}, Greeter)
	self.greeting = greeting
	self.visits = 0
	return self
end

function Greeter:greet(player, times: number, done: (number) -> ())
	self.visits += times
	for index, badge in player.Badges do
		if self.visits > MAX_VISITS then
			print(`{self.greeting}, {player.Name}! Visit {self.visits} ♥`)
		end
	end
	done(self.visits)
end

local mainGreeter = Greeter.new("Olá")
Players.PlayerAdded:Connect(function(player)
	local leader_stats = player:WaitForChild("leaderstats")
	mainGreeter:greet(player, leader_stats.Visits.Value, print)
end)

return Greeter
