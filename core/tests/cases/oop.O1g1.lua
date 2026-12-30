local index = {}
index.__index = index
function index.new(owner, p1)
	local self = setmetatable({}, index)
	self.owner = owner
	self.balance = p1 or 0
	self.history = {}
	return self
end
function index:deposit(amount)
	if amount <= 0 then
		error("deposit must be positive")
	end
	self.balance += amount
	table.insert(self.history, {kind = "deposit", amount = amount})
end
function index:withdraw(amount)
	if self.balance < amount then
		return false, "insufficient funds"
	end
	self.balance -= amount
	table.insert(self.history, {kind = "withdraw", amount = amount})
	return true
end
function index:statement()
	local v2 = {}
	for i, v in ipairs(self.history) do
		v2[i] = ("%s %d"):format(v.kind, v.amount)
	end
	return table.concat(v2, "\n")
end
local index2 = index.new("sam", 100)
index2:deposit(50)
local v3, v4 = index2:withdraw(500)
if not v3 then
	print(v4)
end
print(index2:statement())
