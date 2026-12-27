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
UserInputService.InputBegan:Connect(function(input2, gameProcessed)
	print(describe(input2), gameProcessed)
end)
CollectionService:GetInstanceAddedSignal("Lamp"):Connect(function(p2)
	p2.Enabled = true
end)
local function recolor(p3)
	if p3:IsA("BasePart") then
		p3.Color = Color3.new()
	elseif p3:IsA("Humanoid") then
		p3:TakeDamage(1)
	end
end
local function move(p4)
	p4.CFrame += Vector3.new(0, 1, 0)
end
local function find(p5)
	return p5.Head, p5.Character, p5.Humanoid
end
local function either(player2)
	print(player2.Name)
end
Players.PlayerRemoving:Connect(either)
UserInputService.InputEnded:Connect(either)
return {recolor = recolor, move = move, find = find}
