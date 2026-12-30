-- Saves every script of the game you're in, with where it sits in the game, as one file for
-- `sunberry game`. Run it in an executor; the file lands in its workspace, in the folder "sunberry".
-- Player names are left out: you become "LocalPlayer", and other players' characters are skipped.

local HttpService = game:GetService("HttpService")
local MarketplaceService = game:GetService("MarketplaceService")
local Players = game:GetService("Players")

-- Roblox's own scripts, the same in every game
local SKIP = { CoreGui = true, CorePackages = true, RobloxReplicatedStorage = true, RobloxPluginGuiService = true, ScriptContext = true }
-- what scripts look for besides other scripts
local WANTED = { "LuaSourceContainer", "RemoteEvent", "RemoteFunction", "UnreliableRemoteEvent", "BindableEvent", "BindableFunction", "ObjectValue" }

local bytecodeOf = getscriptbytecode
local nilInstances = getnilinstances or function() return {} end
assert(bytecodeOf and writefile, "sunberry: this executor has no getscriptbytecode or writefile")

local rest = os.clock()
local function breathe()
	if os.clock() - rest > 0.015 then
		task.wait()
		rest = os.clock()
	end
end

local own = Players.LocalPlayer
local strangers = {}
for _, player in Players:GetPlayers() do
	if player ~= own then
		strangers[player] = true
		if player.Character then
			strangers[player.Character] = true
		end
	end
end

local function nameOf(instance: Instance): string
	if own and (instance == own or instance == own.Character) then
		return "LocalPlayer"
	end
	local name = instance.Name
	if utf8.len(name) then
		return name
	end
	-- (JSON has no room for bytes that aren't text)
	return (string.gsub(name, "[\128-\255]", "?"))
end

-- [parent's number or 0, class, name, number of its bytecode or 0]
local tree: { any } = {}
local numbers: { [Instance]: number } = {}

-- the instance's number, or nil when it belongs to another player
local function add(instance: Instance): number?
	local number = numbers[instance]
	if number then
		return number
	end
	if strangers[instance] then
		return nil
	end
	local parent = instance.Parent
	local above = 0
	if parent and parent ~= game then
		local found = add(parent)
		if not found then
			strangers[instance] = true
			return nil
		end
		above = found
	elseif not parent then
		above = -1
	end
	table.insert(tree, { above, instance.ClassName, nameOf(instance), 0 })
	numbers[instance] = #tree
	return #tree
end

local found: { Instance } = {}
local seen: { [Instance]: boolean } = {}
local function look(instance: Instance)
	if seen[instance] then
		return
	end
	for _, class in WANTED do
		if instance:IsA(class) then
			seen[instance] = true
			table.insert(found, instance)
			return
		end
	end
end

for _, service in game:GetChildren() do
	local named, class = pcall(function() return service.ClassName end)
	if named and not SKIP[class] then
		pcall(look, service)
		local fine, all = pcall(service.GetDescendants, service)
		for _, instance in if fine then all else {} do
			pcall(look, instance)
			breathe()
		end
	end
end
for _, instance in nilInstances() do
	-- (scripts that took themselves out of the game)
	pcall(function()
		if instance:IsA("LuaSourceContainer") and not instance:FindFirstAncestorWhichIsA("DataModel") then
			look(instance)
		end
	end)
	breathe()
end

local codes: { string } = {}
local codeNumbers: { [string]: number } = {}
local sizes: { number } = {}
local values = {}
local scripts, missing = 0, 0
for _, instance in found do
	local fine, number = pcall(add, instance)
	if fine and number then
		if instance:IsA("ObjectValue") then
			if instance.Value then
				table.insert(values, { instance, number })
			end
		elseif instance:IsA("LuaSourceContainer") then
			local got, code = pcall(bytecodeOf, instance)
			if got and type(code) == "string" and #code > 0 then
				scripts += 1
				if not codeNumbers[code] then
					table.insert(codes, code)
					table.insert(sizes, #code)
					codeNumbers[code] = #codes
				end
				tree[number][4] = codeNumbers[code]
			elseif instance.ClassName ~= "Script" then
				-- (a Script's code usually stays on the server)
				missing += 1
			end
		end
	end
	breathe()
end
-- what ObjectValues point at, when that's in the file too
local points = {}
for _, value in values do
	local target = numbers[value[1].Value]
	if target then
		table.insert(points, { value[2], target })
	end
end

local title = "Game"
pcall(function()
	title = MarketplaceService:GetProductInfo(game.PlaceId).Name
end)
local index = HttpService:JSONEncode({
	title = if utf8.len(title) then title else "Game",
	place = game.PlaceId,
	version = game.PlaceVersion,
	time = os.time(),
	tree = tree,
	points = points,
	sizes = sizes,
})
if makefolder and not (isfolder and isfolder("sunberry")) then
	pcall(makefolder, "sunberry")
end
local file = `sunberry/{game.PlaceId}-v{game.PlaceVersion}.sbgame`
writefile(file, "SBGAME1\n" .. string.pack("<I4", #index) .. index .. table.concat(codes))
print(`sunberry: saved {scripts} scripts ({#codes} different ones) to {file}` .. if missing > 0 then `, {missing} had no bytecode` else "")
