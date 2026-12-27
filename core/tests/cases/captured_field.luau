-- a local that a function uses is only split from its value where Luau could fold it into a `^`
local Door = workspace.Door
local part = Instance.new("Part")
local everything = workspace
local floor = math.floor
local pi = math.pi

local function open(x)
	Door.Transparency = x
	part.Parent = everything
	print(Door.Name, floor(2.5) ^ 3, pi ^ x)
end

open(1)
Door.Touched:Connect(open)
