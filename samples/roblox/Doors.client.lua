local CollectionService = game:GetService("CollectionService")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local TweenService = game:GetService("TweenService")
local DoorUsed = ReplicatedStorage:WaitForChild("Remotes"):WaitForChild("DoorUsed")
local v1 = TweenInfo.new(0.6, Enum.EasingStyle.Quad, Enum.EasingDirection.Out)
local v2 = {}
local function setOpen(p3, p4)
	local attribute = p3:GetAttribute("ClosedCFrame") or p3.CFrame
	p3:SetAttribute("ClosedCFrame", attribute)
	local v5 = if p4 then attribute * CFrame.new(0, 0, -p3.Size.Z) * CFrame.Angles(0, 1.5707963267948966, 0)
		else attribute
	local v6 = TweenService:Create(p3, v1, {CFrame = v5})
	v6:Play()
	return v6
end
local function setup(Parent)
	if not Parent:IsA("BasePart") then
		return
	end
	local proximityPrompt = Instance.new("ProximityPrompt")
	proximityPrompt.ActionText = "Open"
	proximityPrompt.ObjectText = Parent.Name
	proximityPrompt.HoldDuration = if Parent:GetAttribute("Locked") then 1.5 else 0
	proximityPrompt.Parent = Parent
	proximityPrompt.Triggered:Connect(function()
		if v2[Parent] then
			return
		end
		v2[Parent] = true
		proximityPrompt.Enabled = false
		DoorUsed:FireServer(Parent)
		setOpen(Parent, true).Completed:Wait()
		task.wait(3)
		setOpen(Parent, false).Completed:Wait()
		proximityPrompt.Enabled = true
		v2[Parent] = nil
	end)
end
for _, instance in CollectionService:GetTagged("Door") do
	setup(instance)
end
CollectionService:GetInstanceAddedSignal("Door"):Connect(setup)
CollectionService:GetInstanceRemovedSignal("Door"):Connect(function(p7)
	v2[p7] = nil
	local ProximityPrompt = p7:FindFirstChildOfClass("ProximityPrompt")
	if ProximityPrompt then
		ProximityPrompt:Destroy()
	end
end)
