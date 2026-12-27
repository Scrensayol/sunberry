local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")
local CollectionService = game:GetService("CollectionService")
local function describe(input: InputObject, gui: ScrollingFrame?)
	return input.UserInputType, gui and gui.CanvasPosition
end
local function onPlayer(player: Player)
	player.CharacterAdded:Connect(function(character: Model)
		print(player.Name, character.PrimaryPart)
	end)
end
Players.PlayerAdded:Connect(onPlayer)
UserInputService.InputBegan:Connect(function(input: InputObject, processed: boolean)
	print(input.UserInputType, processed)
end)
CollectionService:GetInstanceAddedSignal("Lamp"):Connect(function(lamp: Instance)
	lamp.Enabled = true
end)
local function recolor(thing: Instance)
	if thing:IsA("BasePart") then
		thing.Color = Color3.new()
	elseif thing:IsA("Humanoid") then
		thing:TakeDamage(1)
	end
end
local function move(part)
	part.CFrame += vector.create(0, 1, 0)
end
local function find(rig)
	return rig.Head, rig.Character, rig.Humanoid
end
local function either(thing)
	print(thing.Name)
end
Players.PlayerRemoving:Connect(either)
UserInputService.InputEnded:Connect(either)
local function halt(thing)
	print(thing)
end
UserInputService.InputEnded:Connect(halt)
halt(5)
local function named(item)
	return item:IsA("KeyCode")
end
return {recolor = recolor, move = move, find = find, named = named}
