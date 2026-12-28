local Players = game:GetService("Players")
local DataStoreService = game:GetService("DataStoreService")
local RunService = game:GetService("RunService")
local dataStore = DataStoreService:GetDataStore("PlayerStats_v2")
local v1 = {Coins = 100, Wins = 0}
local v2 = {}
local function withRetries(p3, p4)
	local v5
	for i = 1, 4 do
		local success, result = pcall(p4)
		if success then
			return true, result
		end
		v5 = result
		warn(`{p3} failed (attempt {i}/{4}): {result}`)
		task.wait(2 ^ i)
	end
	return false, v5
end
local function setupLeaderstats(Parent, p6)
	local folder = Instance.new("Folder")
	folder.Name = "leaderstats"
	for k, v in p6 do
		local intValue = Instance.new("IntValue")
		intValue.Name = k
		intValue.Value = v
		intValue.Parent = folder
	end
	folder.Parent = Parent
end
local function save(player)
	local v7 = v2[player]
	if not v7 then
		return
	end
	local leaderstats = player:FindFirstChild("leaderstats")
	if leaderstats then
		for v in v1 do
			local v8 = leaderstats:FindFirstChild(v)
			if v8 then
				v7[v] = v8.Value
			end
		end
	end
	withRetries(`save {player.UserId}`, function()
		dataStore:UpdateAsync(`player_{player.UserId}`, function()
			return v7
		end)
	end)
end
Players.PlayerAdded:Connect(function(player)
	local v9, v10 = withRetries(`load {player.UserId}`, function()
		return dataStore:GetAsync(`player_{player.UserId}`)
	end)
	if not v9 then
		player:Kick("Couldn't load your data, please rejoin.")
		return
	end
	local v11 = table.clone(v1)
	if type(v10) == "table" then
		for k, v in v10 do
			if v1[k] ~= nil then
				v11[k] = v
			end
		end
	end
	v2[player] = v11
	setupLeaderstats(player, v11)
end)
Players.PlayerRemoving:Connect(function(player)
	save(player)
	v2[player] = nil
end)
task.spawn(function()
	while true do
		task.wait(120)
		for _, player in Players:GetPlayers() do
			task.spawn(save, player)
		end
	end
end)
game:BindToClose(function()
	if RunService:IsStudio() then
		return
	end
	for _, player in Players:GetPlayers() do
		save(player)
	end
end)
