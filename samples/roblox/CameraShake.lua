local RunService = game:GetService("RunService")
local CameraShake = {}
CameraShake.__index = CameraShake
function CameraShake.new(p1)
	local self = setmetatable({}, CameraShake)
	self.camera = p1 or workspace.CurrentCamera
	self.shakes = {}
	self.seed = math.random() * 1000
	self.connection = nil
	return self
end
function CameraShake:Shake(magnitude, duration, p2)
	table.insert(self.shakes, {
		magnitude = magnitude,
		duration = duration,
		rotation = p2 or magnitude * 0.5,
		started = os.clock()
	})
	if not self.connection then
		self.connection = RunService.RenderStepped:Connect(function()
			self:_step()
		end)
	end
end
function CameraShake:_offset(p3)
	local zero, zero2 = Vector3.zero, Vector3.zero
	for i = #self.shakes, 1, -1 do
		local v4 = self.shakes[i]
		local v5 = (p3 - v4.started) / v4.duration
		if v5 >= 1 then
			table.remove(self.shakes, i)
			continue
		end
		local v6 = (1 - v5) ^ 2
		local v7 = p3 * 18
		zero += Vector3.new(math.noise(v7, self.seed, 0), math.noise(self.seed, v7, 0), math.noise(0, self.seed, v7)) * v4.magnitude * v6
		zero2 += Vector3.new(math.noise(v7, 0, self.seed), math.noise(0, v7, self.seed), 0) * v4.rotation * v6
	end
	return zero, zero2
end
function CameraShake:_step()
	local v8, v9 = self:_offset(os.clock())
	if #self.shakes == 0 then
		self:Stop()
		return
	end
	self.camera.CFrame *= CFrame.new(v8) * CFrame.Angles(math.rad(v9.X), math.rad(v9.Y), 0)
end
function CameraShake:Stop()
	table.clear(self.shakes)
	if self.connection then
		self.connection:Disconnect()
		self.connection = nil
	end
end
return CameraShake
