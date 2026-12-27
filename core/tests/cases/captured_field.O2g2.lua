local Door = workspace.Door
local part = Instance.new("Part")
local everything = workspace
local floor = math.floor
local function open(x)
	Door.Transparency = x
	part.Parent = everything
	print(Door.Name, 8, 3.141592653589793 ^ x)
end
open(1)
Door.Touched:Connect(open)
