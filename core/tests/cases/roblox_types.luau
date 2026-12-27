-- the types of Roblox's objects, which the bytecode only says are some type of the host's
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")
local CollectionService = game:GetService("CollectionService")

-- only one type has these members
local function describe(input: InputObject, gui: ScrollingFrame?)
	return input.UserInputType, gui and gui.CanvasPosition
end

-- an event says what it hands over, and so do the events of that
local function onPlayer(player: Player)
	player.CharacterAdded:Connect(function(character: Model)
		print(player.Name, character.PrimaryPart)
	end)
end
Players.PlayerAdded:Connect(onPlayer)
UserInputService.InputBegan:Connect(function(input: InputObject, processed: boolean)
	print(describe(input), processed)
end)
CollectionService:GetInstanceAddedSignal("Lamp"):Connect(function(lamp: PointLight)
	lamp.Enabled = true
end)

-- after asking what it is, only that it's an Instance is sure
local function recolor(thing: Instance)
	if thing:IsA("BasePart") then
		thing.Color = Color3.new()
	elseif thing:IsA("Humanoid") then
		thing:TakeDamage(1)
	end
end

-- these say nothing: several types have them, or they could be children's names
local function move(part: BasePart)
	part.CFrame += Vector3.new(0, 1, 0)
end
local function find(rig: Model)
	return rig.Head, rig.Character, rig.Humanoid
end
-- (a handler of two events)
local function either(thing: Instance)
	print(thing.Name)
end
Players.PlayerRemoving:Connect(either)
UserInputService.InputEnded:Connect(either)
-- (nor one that's called with something else too)
local function halt(thing: Instance)
	print(thing)
end
UserInputService.InputEnded:Connect(halt)
halt(5)
-- (an EnumItem has an IsA too)
local function named(item: EnumItem)
	return item:IsA("KeyCode")
end
return { recolor = recolor, move = move, find = find, named = named }
