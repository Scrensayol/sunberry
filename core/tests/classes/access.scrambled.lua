local class Box
	public limit
	private _field1
	private _field2
	function __init(self, limit)
		self._field1 = {}
		self._field2 = 0
		self.limit = limit
	end
	private function _full(self)
		return self._field2 >= self.limit
	end
	private function _log(...)
		print("log", ...)
	end
	function add(self, ...)
		for _, v in {...} do
			if self:_full() then
				Box._log("full at", v)
				return false, v
			end
			if v ~= nil then
				self._field2 += 1
				self._field1[self._field2] = v
			end
		end
		return true
	end
	function merge(self, b)
		for i = 1, b._field2 do
			local v1 = b._field1[i]
			if not self:_full() then
				self:add(v1)
			end
		end
		local result = self._field2 + b._field2
		if self:_full() then
			return result, "full"
		end
		return result, "room"
	end
	function raw(_, p2)
		return p2["_items"], p2["_other"]
	end
	function drain(self)
		while self._field2 > 0 do
			local removeResult = table.remove(self._field1)
			self._field2 -= 1
			if removeResult == "stop" then
				break
			end
			print(removeResult)
		end
		repeat
			self._field2 = 0
		until self._field2 == 0
	end
end
local v3 = Box(3)
local v4 = Box(2)
print(v3:add(1, 2))
print(v4:add("stop", "x", "y"))
print(v3:merge(v4))
print(v3:raw({_items = "plain", _other = 2}))
v3:drain()
print(v3:merge(v4))
