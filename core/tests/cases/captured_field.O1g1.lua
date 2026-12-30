local Door = workspace.Door
local part = Instance.new("Part")
local parent = workspace
local floor
floor = math.floor
local pi
pi = math.pi
local function open(hit)
	Door.Transparency = hit
	part.Parent = parent
	print(Door.Name, floor(2.5) ^ 3, pi ^ hit)
end
open(1)
Door.Touched:Connect(open)
