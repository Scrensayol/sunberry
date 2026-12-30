local class = {}
class.__index = class
function class.new(owner, p1)
	local self = setmetatable({}, class)
	self.owner = owner
	self.balance = p1 or 0
	self.history = {}
	return self
end
function class:deposit(amount)
	if amount <= 0 then
		error("deposit must be positive")
	end
	self.balance += amount
	table.insert(self.history, {kind = "deposit", amount = amount})
end
function class:withdraw(amount)
	if self.balance < amount then
		return false, "insufficient funds"
	end
	self.balance -= amount
	table.insert(self.history, {kind = "withdraw", amount = amount})
	return true
end
function class:statement()
	local parts = {}
	for i, v in ipairs(self.history) do
		parts[i] = ("%s %d"):format(v.kind, v.amount)
	end
	return table.concat(parts, "\n")
end
local v2 = class.new("sam", 100)
v2:deposit(50)
local ok, v3 = v2:withdraw(500)
if not ok then
	print(v3)
end
print(v2:statement())
