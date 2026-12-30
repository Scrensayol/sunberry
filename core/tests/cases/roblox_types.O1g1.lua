local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")
local CollectionService = game:GetService("CollectionService")
local function describe(input, p1)
	return input.UserInputType, p1 and p1.CanvasPosition
end
local function onPlayer(player)
	player.CharacterAdded:Connect(function(character)
		print(player.Name, character.PrimaryPart)
	end)
end
Players.PlayerAdded:Connect(onPlayer)
UserInputService.InputBegan:Connect(function(input, gameProcessed)
	print(describe(input), gameProcessed)
end)
CollectionService:GetInstanceAddedSignal("Lamp"):Connect(function(p2)
	p2.Enabled = true
end)
local function recolor(humanoid)
	if humanoid:IsA("BasePart") then
		humanoid.Color = Color3.new()
	elseif humanoid:IsA("Humanoid") then
		humanoid:TakeDamage(1)
	end
end
local function move(p3)
	p3.CFrame += Vector3.new(0, 1, 0)
end
local function find(player)
	return player.Head, player.Character, player.Humanoid
end
local function either(player)
	print(player.Name)
end
Players.PlayerRemoving:Connect(either)
UserInputService.InputEnded:Connect(either)
local function halt(input)
	print(input)
end
UserInputService.InputEnded:Connect(halt)
halt(5)
local function named(name)
	return name:IsA("KeyCode")
end
return {recolor = recolor, move = move, find = find, named = named}
